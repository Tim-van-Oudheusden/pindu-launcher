//! Files the user picks through the portal, art fetched from an address, and the folders
//! and programs fullscreen mode's own picker lists (`pindu_core::file_picker`), read off
//! the main thread.

use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use gtk::prelude::*;
use gtk::{gio, glib};
use pindu_core::art::{self, MAX_ART_BYTES, Refusal};
use pindu_core::file_picker::{self, Accept, Entry, Place};
use pindu_core::manual;
use pindu_core::paths::document_portal_parts;
use pindu_core::pe::{self, ExeInfo, Icon};
use pindu_core::sources::desktop::{self, InstalledFlatpak};
use pindu_core::sources::location::HostDirs;
use soup::prelude::*;

/// How much of a fetched image is read at a time.
const CHUNK: usize = 64 * 1024;

/// An image the user picked, with the file extension to store it under.
#[derive(Debug, Clone)]
pub struct PickedImage {
    /// The image file's contents.
    pub bytes: Vec<u8>,
    /// The file extension, without the dot.
    pub extension: String,
}

/// The path of a picked file as the host sees it, for commands run on the host. Inside
/// Flatpak, picked files live under the document portal (`/run/user/<uid>/doc/<id>/…`);
/// the Documents portal tells where they really are.
pub async fn host_path(file: &gio::File) -> Option<PathBuf> {
    let path = file.path()?;
    let Some((doc_id, rest)) = document_portal_parts(&path) else {
        return Some(path);
    };
    let bus = gio::bus_get_future(gio::BusType::Session).await.ok()?;
    let reply = bus
        .call_future(
            Some("org.freedesktop.portal.Documents"),
            "/org/freedesktop/portal/documents",
            "org.freedesktop.portal.Documents",
            "GetHostPaths",
            Some(&(vec![doc_id.clone()],).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await
        .inspect_err(|error| glib::g_warning!("pindu", "No host path for {path:?}: {error}"))
        .ok()?;
    let (paths,): (std::collections::HashMap<String, Vec<u8>>,) = reply.get()?;
    let host = paths.get(&doc_id)?;
    // The portal gives a nul-terminated byte string.
    let host = host.strip_suffix(&[0]).unwrap_or(host);
    let host = PathBuf::from(std::ffi::OsStr::from_bytes(host));
    Some(rest.into_iter().fold(host, |path, part| path.join(part)))
}

/// Reads an image file the user picked.
pub async fn read_image(file: &gio::File) -> Result<PickedImage, String> {
    let (bytes, _) = file
        .load_contents_future()
        .await
        .map_err(|error| error.to_string())?;
    if bytes.len() > MAX_ART_BYTES {
        return Err("the image is too large".into());
    }
    let extension = file
        .basename()
        .as_deref()
        .and_then(Path::extension)
        .map_or_else(
            || "img".to_owned(),
            |ext| ext.to_string_lossy().to_lowercase(),
        );
    Ok(PickedImage {
        bytes: bytes.to_vec(),
        extension,
    })
}

/// Downloads an image from a web address. Only `http` and `https` are fetched, and the
/// answer must say it is an image. The headers are checked before the body is read, and
/// reading stops once the body passes [`MAX_ART_BYTES`].
pub async fn fetch_image(address: &str) -> Result<PickedImage, String> {
    if address.trim().is_empty() {
        return Err("no address was entered".into());
    }
    let uri = glib::Uri::parse(address.trim(), glib::UriFlags::NONE)
        .map_err(|error| error.to_string())?;
    if !matches!(uri.scheme().as_str(), "http" | "https") {
        return Err("only web addresses (http or https) can be used".into());
    }
    let session = crate::config::http_session(crate::config::USER_AGENT);
    let message = soup::Message::from_uri("GET", &uri);
    download_image(&session, &message).await
}

/// Sends `message` on `session` and reads its answer as art, the check every web image
/// goes through: the headers must pass [`art::accept_answer`] before the body is read,
/// and reading stops once the body passes [`MAX_ART_BYTES`]. The extension comes from the
/// answer's content type. On a refusal `message` still holds the status it answered with.
pub(crate) async fn download_image(
    session: &soup::Session,
    message: &soup::Message,
) -> Result<PickedImage, String> {
    let input = session
        .send_future(message, glib::Priority::DEFAULT)
        .await
        .map_err(|error| error.to_string())?;
    let content_type = message
        .response_headers()
        .and_then(|headers| headers.content_type().map(|(kind, _)| kind.to_string()))
        .unwrap_or_default();
    // libsoup gives 0 when the answer has no `Content-Length`.
    let content_length = message
        .response_headers()
        .and_then(|headers| u64::try_from(headers.content_length()).ok())
        .filter(|length| *length > 0);
    let extension = art::accept_answer(message.status_code(), &content_type, content_length)
        .map_err(|refusal| refusal.to_string())?;
    let mut bytes = Vec::new();
    loop {
        let chunk = input
            .read_bytes_future(CHUNK, glib::Priority::DEFAULT)
            .await
            .map_err(|error| error.to_string())?;
        if chunk.is_empty() {
            break;
        }
        if bytes.len() + chunk.len() > MAX_ART_BYTES {
            return Err(Refusal::TooLarge.to_string());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(PickedImage {
        bytes,
        extension: extension.to_owned(),
    })
}

/// The places fullscreen mode's picker starts from that the launcher can read: the Games
/// folder, the home folder and the drives mounted for this user.
pub async fn picker_places() -> Vec<Place> {
    gio::spawn_blocking(|| {
        let home = std::env::home_dir().unwrap_or_default();
        let user = glib::user_name();
        file_picker::places(
            &home,
            &file_picker::removable_media(&user.to_string_lossy()),
        )
    })
    .await
    .unwrap_or_default()
}

/// The subfolders of `folder` and the files `accept` takes, for fullscreen mode's picker.
pub async fn list_folder(folder: PathBuf, accept: Accept) -> Result<Vec<Entry>, String> {
    gio::spawn_blocking(move || file_picker::list(&folder, accept).map_err(|e| e.to_string()))
        .await
        .unwrap_or_else(|_| Err("the folder could not be read".into()))
}

/// The programs in a game folder, relative to it: Windows programs for a Windows game,
/// files with an execute bit for a native one (see `pindu_core::manual`).
pub async fn game_programs(folder: PathBuf, windows: bool) -> Vec<PathBuf> {
    gio::spawn_blocking(move || {
        if windows {
            manual::find_windows_executables(&folder)
        } else {
            manual::find_executables(&folder)
        }
    })
    .await
    .unwrap_or_default()
}

/// A Windows program's own title and icon.
pub async fn windows_program(path: PathBuf) -> ExeInfo {
    gio::spawn_blocking(move || pe::read_exe(&path))
        .await
        .unwrap_or_default()
}

/// The installed Flatpak apps found in the user's and system's Flatpak exports.
pub async fn installed_flatpaks() -> Vec<InstalledFlatpak> {
    gio::spawn_blocking(|| desktop::installed_flatpaks(&HostDirs::from_env()))
        .await
        .unwrap_or_default()
}

/// Reads an exported PNG or SVG icon file (such as an installed Flatpak's icon).
pub async fn read_icon(path: PathBuf) -> Option<Icon> {
    gio::spawn_blocking(move || manual::read_icon(&path))
        .await
        .ok()
        .flatten()
}

/// The Windows programs in a prefix, to tell afterwards what an installer added.
pub async fn prefix_programs(prefix: PathBuf) -> Vec<PathBuf> {
    gio::spawn_blocking(move || manual::prefix_programs(&prefix))
        .await
        .unwrap_or_default()
}

/// What an installer added to `prefix`, which held `before`: the folder of the programs
/// it installed and those programs, relative to it.
pub async fn installed_programs(
    prefix: PathBuf,
    before: Vec<PathBuf>,
) -> Option<(PathBuf, Vec<PathBuf>)> {
    gio::spawn_blocking(move || {
        manual::installed_programs(&before, &manual::prefix_programs(&prefix))
    })
    .await
    .ok()
    .flatten()
}
