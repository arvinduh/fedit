//! The desktop app's window.
//!
//! Hands what the screen asks for to [`fedit_app`], which knows how saves work.
//! What is left here needs a window: folder pickers, serving pictures, and
//! asking about unsaved changes before the window closes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![expect(
  clippy::needless_pass_by_value,
  reason = "tauri gives commands their arguments by value"
)]

use std::path;
use std::sync;

use fedit_app::Catalog;
use fedit_app::Change;
use fedit_app::Session;
use fedit_app::art;
use fedit_app::art::Art;
use fedit_app::session;
use fedit_app::view;
use tauri::Emitter;
use tauri::Manager;
use tauri::http;

/// Tells the screen to ask about unsaved changes, because the window is
/// about to close.
const LEAVE: &str = "leave";

/// What the window has open.
struct App {
  /// The save folder.
  session: sync::Mutex<Option<Session>>,
  /// Pictures the person has added.
  art: sync::Mutex<Art>,
}

/// Why nothing happened, worded for the person.
type Reason = String;

/// What the screen needs once, when it starts.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Start {
  /// Names of everything in the game.
  catalog: Catalog,
  /// Pictures the person has added.
  art: Art,
}

/// Locks a value. A panic elsewhere can't have left it half changed, because
/// changes go to a copy.
fn lock<T>(value: &sync::Mutex<T>) -> sync::MutexGuard<'_, T> {
  value.lock().unwrap_or_else(sync::PoisonError::into_inner)
}

impl App {
  /// Does something to the open folder.
  fn with<T>(
    &self,
    act: impl FnOnce(&mut Session) -> Result<T, fedit_app::Error>,
  ) -> Result<T, Reason> {
    let mut session = lock(&self.session);
    let session = session.as_mut().ok_or("No save is open.")?;
    act(session).map_err(|error| error.to_string())
  }
}

#[tauri::command]
fn start(app: tauri::State<'_, App>) -> Start {
  Start {
    catalog: Catalog::new(),
    art: lock(&app.art).clone(),
  }
}

/// Opens a folder or a save. Unsaved changes are lost, so the screen asks first.
#[tauri::command]
fn open(
  app: tauri::State<'_, App>,
  path: path::PathBuf,
) -> Result<session::View, Reason> {
  let opened = Session::open(path).map_err(|error| error.to_string())?;
  let view = opened.view();
  *lock(&app.session) = Some(opened);
  Ok(view)
}

#[tauri::command]
fn change(
  app: tauri::State<'_, App>,
  change: Change,
) -> Result<session::View, Reason> {
  app.with(|session| {
    session.change(&change)?;
    Ok(session.view_of_change())
  })
}

#[tauri::command]
fn preview(
  app: tauri::State<'_, App>,
  unit: usize,
  class: u8,
) -> Result<view::Unit, Reason> {
  app.with(|session| session.preview(unit, class))
}

#[tauri::command]
fn undo(app: tauri::State<'_, App>) -> Result<session::View, Reason> {
  app.with(|session| {
    session.undo();
    Ok(session.view_of_change())
  })
}

#[tauri::command]
fn redo(app: tauri::State<'_, App>) -> Result<session::View, Reason> {
  app.with(|session| {
    session.redo();
    Ok(session.view_of_change())
  })
}

#[tauri::command]
fn save(app: tauri::State<'_, App>) -> Result<session::View, Reason> {
  app.with(|session| {
    session.save()?;
    Ok(session.view())
  })
}

/// Asks for a folder. Returns nothing if the person changed their mind.
#[tauri::command]
async fn pick_folder(title: String) -> Option<path::PathBuf> {
  let dialog = rfd::AsyncFileDialog::new().set_title(title);
  let folder = dialog.pick_folder().await?;
  Some(folder.path().to_path_buf())
}

/// Copies the pictures in a folder, and returns all there are now.
#[tauri::command]
fn add_art(
  app: tauri::State<'_, App>,
  path: path::PathBuf,
) -> Result<Art, Reason> {
  let count = Art::add(&path).map_err(|error| error.to_string())?;
  if count == 0 {
    return Err(format!(
      "No pictures found. fedit looks for folders called {} in there.",
      art::KINDS.join(", ")
    ));
  }
  let mut art = lock(&app.art);
  *art = Art::find();
  Ok(art.clone())
}

/// Closes the window, whatever isn't saved.
#[tauri::command]
fn close(window: tauri::Window) -> Result<(), Reason> {
  window.destroy().map_err(|error| error.to_string())
}

/// Serves a picture that was found, such as `/portraits/chrom`.
fn picture(app: &App, path: &str) -> http::Response<Vec<u8>> {
  let found = path
    .trim_start_matches('/')
    .split_once('/')
    .and_then(|(kind, name)| lock(&app.art).read(kind, name));
  let (status, (bytes, format)) = found.map_or(
    (http::StatusCode::NOT_FOUND, (Vec::new(), "text/plain")),
    |picture| (http::StatusCode::OK, picture),
  );
  let mut response = http::Response::new(bytes);
  *response.status_mut() = status;
  let headers = response.headers_mut();
  let format = http::HeaderValue::from_static(format);
  headers.insert(http::header::CONTENT_TYPE, format);
  let an_hour = http::HeaderValue::from_static("max-age=3600");
  headers.insert(http::header::CACHE_CONTROL, an_hour);
  response
}

/// Shows the page of a running `npm run dev`, which updates while it is edited.
fn use_dev_server(app: &tauri::App) {
  let address = std::net::SocketAddr::from(([127, 0, 0, 1], 5173));
  let wait = std::time::Duration::from_millis(50);
  let is_running = std::net::TcpStream::connect_timeout(&address, wait).is_ok();
  if let Some(window) = app.get_webview_window("main")
    && let Ok(url) = "http://localhost:5173".parse::<tauri::Url>()
    && is_running
  {
    let _ = window.navigate(url);
  }
}

fn main() {
  tauri::Builder::default()
    .manage(App {
      session: sync::Mutex::new(None),
      art: sync::Mutex::new(Art::find()),
    })
    .setup(|app| {
      if cfg!(debug_assertions) {
        use_dev_server(app);
      }
      Ok(())
    })
    .register_uri_scheme_protocol("art", |context, request| {
      let app = context.app_handle().state::<App>();
      picture(&app, request.uri().path())
    })
    .on_window_event(|window, event| {
      let tauri::WindowEvent::CloseRequested { api, .. } = event else {
        return;
      };
      let app = window.state::<App>();
      let session = lock(&app.session);
      if session.as_ref().is_some_and(Session::has_changes) {
        api.prevent_close();
        let _ = window.emit(LEAVE, ());
      }
    })
    .invoke_handler(tauri::generate_handler![
      start,
      open,
      change,
      preview,
      undo,
      redo,
      save,
      pick_folder,
      add_art,
      close,
    ])
    .run(tauri::generate_context!())
    .expect("start the desktop app");
}
