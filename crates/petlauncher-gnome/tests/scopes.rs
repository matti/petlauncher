//! The stop of the empty scopes of the global key, against a mock systemd on
//! a private bus. No call reaches the systemd of the owner.

mod support;

use petlauncher_gnome::stop_empty_shortcut_scopes;
use support::PrivateBus;

const LIST_CALL: &str =
    "ListUnitsByPatterns (asas) (['active'], ['app-gnome-petlauncher-*.scope'])";

#[test]
fn an_empty_scope_of_the_global_key_stops() {
    let session = PrivateBus::start();
    let systemd = support::systemd(&session, &[("app-gnome-petlauncher-703792.scope", &[])]);

    let stopped = stop_empty_shortcut_scopes(&session.connect()).unwrap();

    assert_eq!(stopped, ["app-gnome-petlauncher-703792.scope"]);
    assert_eq!(
        systemd.calls(),
        [
            LIST_CALL,
            "GetUnitProcesses (s) ('app-gnome-petlauncher-703792.scope',)",
            "StopUnit (ss) ('app-gnome-petlauncher-703792.scope', 'replace')",
        ]
    );
}

#[test]
fn a_scope_with_a_process_stays() {
    let session = PrivateBus::start();
    let systemd = support::systemd(
        &session,
        &[
            ("app-gnome-petlauncher-101.scope", &[101]),
            ("app-gnome-petlauncher-102.scope", &[]),
        ],
    );

    let stopped = stop_empty_shortcut_scopes(&session.connect()).unwrap();

    assert_eq!(stopped, ["app-gnome-petlauncher-102.scope"]);
    assert!(!systemd
        .calls()
        .contains(&"StopUnit (ss) ('app-gnome-petlauncher-101.scope', 'replace')".to_string()));
}

#[test]
fn the_scope_of_the_program_and_the_scopes_of_other_commands_stay() {
    let session = PrivateBus::start();
    let systemd = support::systemd(
        &session,
        &[
            ("app-gnome-pet.repo.Petlauncher-60986.scope", &[]),
            ("app-gnome-gapplication-4242.scope", &[]),
        ],
    );

    let stopped = stop_empty_shortcut_scopes(&session.connect()).unwrap();

    assert!(stopped.is_empty(), "{stopped:?}");
    assert_eq!(systemd.calls(), [LIST_CALL]);
}

#[test]
fn a_second_stop_finds_nothing() {
    let session = PrivateBus::start();
    let _systemd = support::systemd(&session, &[("app-gnome-petlauncher-7.scope", &[])]);
    let connection = session.connect();
    stop_empty_shortcut_scopes(&connection).unwrap();

    let stopped = stop_empty_shortcut_scopes(&connection).unwrap();

    assert!(stopped.is_empty(), "{stopped:?}");
}

#[test]
fn with_no_systemd_on_the_bus_the_stop_is_an_error() {
    let session = PrivateBus::start();

    let error = stop_empty_shortcut_scopes(&session.connect()).unwrap_err();

    assert!(error.0.contains("ListUnitsByPatterns"), "{error}");
}
