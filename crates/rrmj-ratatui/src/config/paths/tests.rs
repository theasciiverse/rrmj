use super::*;

/// The state folder in an environment of only these variables.
fn state(windows: bool, vars: &[(&str, &str)]) -> PathBuf {
    let find = |name: &str| vars.iter().find(|(n, _)| *n == name);
    state_dir(|name| find(name).map(|(_, value)| value.into()), windows)
}

#[cfg(unix)]
#[test]
fn an_empty_or_relative_xdg_directory_is_ignored() {
    let home = ("HOME", "/home/p");
    let named = |value| state(false, &[home, ("XDG_STATE_HOME", value)]);
    assert_eq!(named("/xdg"), Path::new("/xdg/rrmj"));
    for ignored in [named(""), named("state"), state(false, &[home])] {
        assert_eq!(ignored, Path::new("/home/p/.local/state/rrmj"));
    }
}

#[cfg(unix)]
#[test]
fn windows_has_its_own_folder_unless_xdg_names_one() {
    let local = ("LOCALAPPDATA", "/local");
    assert_eq!(state(true, &[local]), Path::new("/local/rrmj"));
    let both = state(true, &[local, ("XDG_STATE_HOME", "/xdg")]);
    assert_eq!(both, Path::new("/xdg/rrmj"));
    assert_eq!(
        state(true, &[("USERPROFILE", "/users/p")]),
        Path::new("/users/p/.local/state/rrmj")
    );
}
