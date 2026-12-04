//! The empty systemd scopes of the global key. gsd-media-keys starts the
//! command of a custom shortcut and then asks systemd for a scope with the
//! name `app-gnome-<first word of the command>-<PID>.scope`.
//! `petlauncher toggle` can stop before systemd makes the scope. Then the
//! scope gets no process, and systemd 255 keeps it active until the owner
//! logs out. `docs/gnome-desktop.md` gives the evidence.

use glib::variant::ToVariant;
use petlauncher_core::DesktopError;

/// The scopes of `TOGGLE_COMMAND`. The scope of the program itself is
/// `app-gnome-pet.repo.Petlauncher-<PID>.scope` and does not match.
pub const SHORTCUT_SCOPES: &str = "app-gnome-petlauncher-*.scope";

const TIMEOUT_MS: i32 = 5_000;

/// Stops each active scope of `SHORTCUT_SCOPES` that has no process, and
/// gives the names of the stopped scopes. Only an explicit move, such as
/// `AttachProcessesToUnit`, can put a process into an empty scope, so the
/// stop ends no process of the global key. `session` is the session bus,
/// where the systemd user manager has the name `org.freedesktop.systemd1`.
pub fn stop_empty_shortcut_scopes(
    session: &gio::DBusConnection,
) -> Result<Vec<String>, DesktopError> {
    let units = call_manager(
        session,
        "ListUnitsByPatterns",
        (vec!["active"], vec![SHORTCUT_SCOPES]).to_variant(),
        "(a(ssssssouso))",
    )?;
    let mut stopped = Vec::new();
    for unit in units.child_value(0).iter() {
        let name: String = unit
            .child_value(0)
            .get()
            .expect("the reply type is checked");
        let processes = call_manager(
            session,
            "GetUnitProcesses",
            (name.as_str(),).to_variant(),
            "(a(sus))",
        )?;
        if processes.child_value(0).n_children() == 0 {
            call_manager(
                session,
                "StopUnit",
                (name.as_str(), "replace").to_variant(),
                "(o)",
            )?;
            stopped.push(name);
        }
    }
    Ok(stopped)
}

fn call_manager(
    session: &gio::DBusConnection,
    method: &str,
    arguments: glib::Variant,
    reply_type: &str,
) -> Result<glib::Variant, DesktopError> {
    session
        .call_sync(
            Some("org.freedesktop.systemd1"),
            "/org/freedesktop/systemd1",
            "org.freedesktop.systemd1.Manager",
            method,
            Some(&arguments),
            Some(glib::VariantTy::new(reply_type).expect("a valid type")),
            gio::DBusCallFlags::NONE,
            TIMEOUT_MS,
            gio::Cancellable::NONE,
        )
        .map_err(|error| DesktopError(format!("systemd {method} failed: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TOGGLE_COMMAND;

    #[test]
    fn the_pattern_has_the_first_word_of_the_toggle_command() {
        let program = TOGGLE_COMMAND.split(' ').next().unwrap();
        assert_eq!(SHORTCUT_SCOPES, format!("app-gnome-{program}-*.scope"));
    }
}
