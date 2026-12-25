//! Huffman tree data structures and frequency counters.
//!
//! Owns node representations and symbol code types for tree building.

use std::cmp;
use std::collections;

use crate::error;

/// Bit code representation for an 8-bit symbol.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Code {
  /// Code bits packed MSB-first.
  pub bits: u32,
  /// Bit length of the code.
  pub len: u8,
}

/// A binary tree node in the flat tree arena.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Node {
  /// Leaf node carrying an 8-bit symbol.
  Leaf {
    /// Symbol value.
    symbol: u8,
  },
  /// Internal node pointing to left and right arena indices.
  Internal {
    /// Arena index of left child (bit 0).
    left: usize,
    /// Arena index of right child (bit 1).
    right: usize,
  },
}

/// Builds a Huffman tree arena and root index from payload frequencies.
#[must_use]
pub fn build_tree(payload: &[u8]) -> (Vec<Node>, usize) {
  let mut freq = [0u32; 256];
  for &b in payload {
    freq[usize::from(b)] += 1;
  }
  let (mut heap, mut arena) = (collections::BinaryHeap::new(), Vec::new());
  for sym in 0u8..=255 {
    let count = freq[usize::from(sym)];
    if count > 0 {
      let idx = arena.len();
      arena.push(Node::Leaf { symbol: sym });
      heap.push(cmp::Reverse((count, idx, idx)));
    }
  }
  for sym in [0u8, 1u8] {
    if heap.len() >= 2 {
      break;
    }
    if freq[usize::from(sym)] == 0 {
      let idx = arena.len();
      arena.push(Node::Leaf { symbol: sym });
      heap.push(cmp::Reverse((0, idx, idx)));
    }
  }
  while heap.len() > 1 {
    let (Some(cmp::Reverse((w1, _, n1))), Some(cmp::Reverse((w2, _, n2)))) =
      (heap.pop(), heap.pop())
    else {
      break;
    };
    let idx = arena.len();
    arena.push(Node::Internal {
      left: n1,
      right: n2,
    });
    heap.push(cmp::Reverse((w1 + w2, idx, idx)));
  }
  let root = heap.pop().map_or(0, |cmp::Reverse((_, _, n))| n);
  (arena, root)
}

/// Builds bit code representation for all 256 symbols from tree arena.
#[must_use]
pub fn build_codes(arena: &[Node], root: usize) -> [Code; 256] {
  let mut codes = [Code::default(); 256];
  fill_codes(arena, root, 0, 0, &mut codes);
  codes
}

/// Recursively traverses tree to populate symbol codes.
fn fill_codes(
  arena: &[Node],
  idx: usize,
  bits: u32,
  len: u8,
  codes: &mut [Code; 256],
) {
  match arena.get(idx) {
    Some(Node::Leaf { symbol }) => {
      codes[usize::from(*symbol)] = Code {
        bits,
        len: len.max(1),
      };
    }
    Some(Node::Internal { left, right }) => {
      fill_codes(arena, *left, bits << 1, len + 1, codes);
      fill_codes(arena, *right, (bits << 1) | 1, len + 1, codes);
    }
    None => {}
  }
}

/// Builds the Nintendo 0x28 tree table byte stream.
///
/// The table starts with its size and the root, then holds one pair of bytes
/// for each internal node: its two children.
///
/// # Errors
///
/// Fails if a node would be too far from its children for the format.
pub fn build_tree_table(
  arena: &[Node],
  root: usize,
) -> Result<Vec<u8>, error::Error> {
  let order = order_pairs(arena, root)?;
  let mut table = vec![0; (order.len() + 1) * 2];
  // Where each internal node's own byte is. The root's follows the size, and
  // the others are in their parent's pair.
  let mut bytes_at = vec![1; arena.len()];
  for (pair, &node) in (1usize..).zip(&order) {
    let Node::Internal { left, right } = arena[node] else {
      return Err(error::Error::CorruptHuffmanTree);
    };
    let at: usize = bytes_at[node];
    let mut flags = match u8::try_from(pair - at / 2 - 1) {
      Ok(distance) if usize::from(distance) < REACH => distance,
      _ => return Err(error::Error::TreeTooWide),
    };
    for (child, leaf_flag, child_at) in
      [(left, 0x80, pair * 2), (right, 0x40, pair * 2 + 1)]
    {
      if let Node::Leaf { symbol } = arena[child] {
        flags |= leaf_flag;
        table[child_at] = symbol;
      } else {
        bytes_at[child] = child_at;
      }
    }
    table[at] = flags;
  }
  while !table.len().is_multiple_of(4) {
    table.push(0);
  }
  let half = (table.len() / 2) - 1;
  table[0] =
    u8::try_from(half).map_err(|_| error::Error::CorruptHuffmanTree)?;
  Ok(table)
}

/// Farthest a node's pair can be from the pair the node itself is in.
///
/// A node has six bits for the distance, which is stored less one.
const REACH: usize = 0x40;

/// An internal node whose pair hasn't been given a place yet.
struct Waiting {
  /// Arena index.
  node: usize,
  /// Last pair that is still in reach.
  last_pair: usize,
}

/// Chooses the order in which the internal nodes' pairs go into the table.
///
/// Level by level is the obvious order, but a level can hold more nodes than a
/// parent can reach across, and then the tree doesn't fit the format. Finishing
/// small branches first keeps few nodes waiting. A node that is about to go out
/// of reach takes its turn before that.
fn order_pairs(
  arena: &[Node],
  root: usize,
) -> Result<Vec<usize>, error::Error> {
  let sizes = branch_sizes(arena);
  let internal = |node: usize| sizes.get(node).is_some_and(|&size| size > 0);
  let mut order = Vec::new();
  // Always sorted by last pair, because each new one reaches farthest.
  let mut waiting = Vec::new();
  if internal(root) {
    waiting.push(Waiting {
      node: root,
      last_pair: REACH,
    });
  }
  while !waiting.is_empty() {
    let pair = order.len() + 1;
    // A node with no turn to spare has to go now, or one that is due sooner.
    let due = (pair..)
      .zip(&waiting)
      .position(|(turn, node)| node.last_pair <= turn)
      .unwrap_or(waiting.len() - 1);
    let next = (0..=due)
      .rev()
      .min_by_key(|&at| sizes[waiting[at].node])
      .unwrap_or(due);
    let node = waiting.remove(next).node;
    order.push(node);
    if let Node::Internal { left, right } = arena[node] {
      let children = [left, right].into_iter().filter(|&child| internal(child));
      waiting.extend(children.map(|node| Waiting {
        node,
        last_pair: pair + REACH,
      }));
    }
    if waiting.len() > REACH {
      return Err(error::Error::TreeTooWide);
    }
  }
  Ok(order)
}

/// Counts the internal nodes in the branch below each node, itself included.
///
/// Children always come before their parent in the arena.
fn branch_sizes(arena: &[Node]) -> Vec<usize> {
  let mut sizes = Vec::with_capacity(arena.len());
  for node in arena {
    sizes.push(match *node {
      Node::Leaf { .. } => 0,
      Node::Internal { left, right } => 1 + sizes[left] + sizes[right],
    });
  }
  sizes
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_node_and_code() {
    let leaf = Node::Leaf { symbol: 0x42 };
    let internal = Node::Internal { left: 0, right: 1 };
    assert_ne!(leaf, internal, "leaf and internal are distinct");
    let code = Code {
      bits: 0b101,
      len: 3,
    };
    assert_eq!(code.len, 3, "code len");
  }

  #[test]
  fn test_build_tree_and_codes() {
    let (arena, root) = build_tree(b"hello huffman");
    let codes = build_codes(&arena, root);
    assert!(codes[usize::from(b'h')].len > 0, "symbol h encoded");
  }
}
