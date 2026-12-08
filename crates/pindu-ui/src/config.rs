//! Build-time configuration. Meson passes the install paths to cargo through the environment;
//! plain cargo builds fall back to the `/usr` layout.

/// `…-devel` in development builds; see the `profile` Meson option.
pub const APP_ID: &str = match option_env!("PINDU_APP_ID") {
    Some(id) => id,
    None => "io.github.tim_van_oudheusden.pindu-launcher",
};
/// The GResource path the application's resources live under.
pub const RESOURCE_BASE_PATH: &str = "/io/github/tim_van_oudheusden/pindu-launcher";
/// The gettext domain of the translations.
pub const GETTEXT_PACKAGE: &str = "pindu-launcher";
/// The crate version, shown in the About dialog.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The HTTP `User-Agent` the application's own soup sessions send.
pub(crate) const USER_AGENT: &str = concat!("pindu-launcher/", env!("CARGO_PKG_VERSION"));
/// Seconds a soup session waits on its socket (connecting, or for more data) before the request fails.
///
/// libsoup's `SoupSession:timeout` defaults to 0, which never gives up, so a server that stalls would keep a
/// SteamGridDB art run and its toast going forever. The timeout is an I/O idle limit, not a cap on the whole
/// transfer: a slow but steady download, such as a large Proton tarball, keeps going while data arrives. 30 s
/// is long enough for a slow network and short enough that a stalled run ends promptly.
pub(crate) const HTTP_TIMEOUT_SECS: u32 = 30;

/// A soup session sending `user_agent` that gives up on a stalled connection after [`HTTP_TIMEOUT_SECS`].
pub(crate) fn http_session(user_agent: &str) -> soup::Session {
    use soup::prelude::SessionExt;
    let session = soup::Session::new();
    session.set_user_agent(user_agent);
    session.set_timeout(HTTP_TIMEOUT_SECS);
    session
}

/// Where the compiled translations are installed.
pub const LOCALEDIR: &str = match option_env!("PINDU_LOCALEDIR") {
    Some(dir) => dir,
    None => "/usr/share/locale",
};

/// Where the application's data, such as `resources.gresource`, is installed.
pub const PKGDATADIR: &str = match option_env!("PINDU_PKGDATADIR") {
    Some(dir) => dir,
    None => "/usr/share/pindu-launcher",
};

/// Where the programs that come with the application, such as its bundled external
/// importers, are installed.
pub const PKGLIBEXECDIR: &str = match option_env!("PINDU_PKGLIBEXECDIR") {
    Some(dir) => dir,
    None => "/usr/libexec/pindu-launcher",
};

#[cfg(test)]
mod tests {
    use super::*;
    use soup::prelude::SessionExt;

    #[test]
    fn http_sessions_time_out_instead_of_waiting_forever() {
        let session = http_session("test/1");
        assert_eq!(session.timeout(), HTTP_TIMEOUT_SECS);
        assert_ne!(session.timeout(), 0);
        assert_eq!(session.user_agent().as_deref(), Some("test/1"));
    }
}
