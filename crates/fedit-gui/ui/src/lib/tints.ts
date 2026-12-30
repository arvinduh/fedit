/**
 * The color each character is known by, from their hair or clothes. The whole
 * screen takes its colors from the one it shows.
 */
const TINTS: Record<string, string> = {
  chrom: "#3a4f95",
  robin_m: "#6a4f93",
  robin_f: "#6a4f93",
  lissa: "#8a6712",
  frederick: "#46698f",
  sully: "#b02a2a",
  virion: "#3a6b8c",
  stahl: "#4b7245",
  vaike: "#8d6420",
  miriel: "#8e2f3a",
  sumia: "#945864",
  kellam: "#a35c14",
  donnel: "#6b6f3a",
  lon_qu: "#31607a",
  ricken: "#36688c",
  maribelle: "#b34a60",
  panne: "#7a5a48",
  gaius: "#b34b1a",
  cordelia: "#ab2f22",
  gregor: "#a64a2a",
  nowi: "#447a33",
  libra: "#8f7434",
  tharja: "#5a4a8a",
  anna: "#b23a2c",
  olivia: "#ad4a74",
  cherche: "#a82b3f",
  henry: "#7a5aa0",
  say_ri: "#70508a",
  tiki: "#2f7d57",
  basilio: "#7c4f35",
  flavia: "#a8542a",
  lucina: "#2563a8",
  owain: "#96701c",
  inigo: "#4a6fa5",
  brady: "#7d6a4a",
  kjelle: "#5d6b7e",
  cynthia: "#3c78a0",
  severa: "#a03c3c",
  gerome: "#8a3040",
  morgan_m: "#4d5a9c",
  morgan_f: "#4d5a9c",
  yarne: "#7a5c40",
  laurent: "#84383c",
  noire: "#4f4a7d",
  nah: "#a06a24",
  gangrel: "#b04a1e",
  walhart: "#a32626",
  emmeryn: "#5f8a5a",
  yen_fay: "#544f86",
  aversa: "#6d3f7d",
  priam: "#33589c",
};
const OTHER = "#56607a";

/** Least difference between the strongest and weakest part of a color. */
const COLORFUL = 40;

/** Robin's hair decides, unless it is white, grey or black. */
export function tintOf(character: string, hair: string | null): string {
  const known = TINTS[character] ?? OTHER;
  if (!hair) return known;
  const parts = [1, 3, 5].map((at) => parseInt(hair.slice(at, at + 2), 16));
  return Math.max(...parts) - Math.min(...parts) < COLORFUL ? known : hair;
}
