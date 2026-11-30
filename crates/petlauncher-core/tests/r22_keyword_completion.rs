//! R22: the start of a keyword suggests the shortcut, and Tab completes the
//! keyword.

mod common;

use common::{fake_applications, search_with, titles, TempHome};
use petlauncher_core::config::{Settings, Shortcut};
use petlauncher_core::{activate, Action, Key, Mode, Slot};

fn shortcut(name: &str, keyword: &str) -> Shortcut {
    Shortcut {
        name: name.into(),
        keyword: keyword.into(),
        cmd: format!("https://{keyword}.example.com/%s"),
        ..Shortcut::default()
    }
}

fn jira() -> Shortcut {
    shortcut("Jira", "jira")
}

fn google() -> Shortcut {
    Shortcut {
        is_default_search: true,
        ..shortcut("Google", "g")
    }
}

#[test]
fn r22_step1_the_start_of_a_keyword_shows_the_shortcut_as_the_first_row() {
    let home = TempHome::new();
    let mut engine = home.engine();
    engine.register(
        Slot::Applications,
        fake_applications(home.dir("applications")),
    );
    let forge = shortcut("Forge", "firmware");

    let results = search_with(&engine, "fi", &Settings::default(), &[jira(), forge]);

    assert_eq!(results.mode, Mode::General);
    assert_eq!(titles(&results), ["Forge", "Firefox", "Files"]);
    assert_eq!(results.selected, Some(0));
}

#[test]
fn r22_step2_the_completion_of_the_first_row_with_an_argument_opens_the_shortcut() {
    let home = TempHome::new();
    let engine = home.engine();
    let shortcuts = [google(), jira()];
    let suggested = search_with(&engine, "ji", &Settings::default(), &shortcuts);
    let completion = suggested.rows[0].completion.clone().unwrap();

    let completed = search_with(
        &engine,
        &format!("{completion}1234"),
        &Settings::default(),
        &shortcuts,
    );

    assert_eq!(completion, "jira ");
    assert_eq!(
        activate(&completed, completed.selected, Key::Enter).action,
        Action::OpenUrl {
            url: "https://jira.example.com/1234".into(),
            browser: None,
        }
    );
}

#[test]
fn r22_the_full_keyword_comes_before_the_longer_keywords_in_the_order_of_the_file() {
    let home = TempHome::new();
    let engine = home.engine();
    let shortcuts = [
        shortcut("GitLab", "gl"),
        shortcut("GitHub", "gh"),
        google(),
        jira(),
    ];

    let results = search_with(&engine, "g", &Settings::default(), &shortcuts);

    assert_eq!(titles(&results)[..3], ["Google", "GitLab", "GitHub"]);
    assert!(!titles(&results).contains(&"Jira"));
}

#[test]
fn r22_the_start_of_a_keyword_ignores_letter_case_and_the_completion_has_the_keyword() {
    let home = TempHome::new();
    let engine = home.engine();

    let results = search_with(&engine, "JI", &Settings::default(), &[jira()]);

    assert_eq!(results.rows[0].completion.as_deref(), Some("jira "));
}

#[test]
fn r22_the_full_keyword_also_has_a_completion() {
    let home = TempHome::new();
    let engine = home.engine();

    let results = search_with(&engine, "jira", &Settings::default(), &[jira()]);

    assert_eq!(results.rows[0].completion.as_deref(), Some("jira "));
}

#[test]
fn r22_text_inside_a_keyword_and_a_start_of_a_name_suggest_nothing() {
    let home = TempHome::new();
    let engine = home.engine();
    let shortcuts = [shortcut("Tickets", "jira")];

    for query in ["ira", "tick", "jirax"] {
        let results = search_with(&engine, query, &Settings::default(), &shortcuts);

        assert!(results.rows.is_empty(), "{query}");
    }
}

#[test]
fn r22_enter_on_a_suggestion_is_enter_on_the_full_keyword() {
    let home = TempHome::new();
    let engine = home.engine();
    let spur = Shortcut {
        cmd_without_argument: "https://spur.example.com/list".into(),
        ..shortcut("Spur", "spur")
    };
    let shortcuts = [spur, jira()];
    let enter = |query: &str| {
        let results = search_with(&engine, query, &Settings::default(), &shortcuts);
        activate(&results, results.selected, Key::Enter).action
    };

    let with_target = enter("sp");
    let needs_argument = enter("ji");

    assert_eq!(
        with_target,
        Action::OpenUrl {
            url: "https://spur.example.com/list".into(),
            browser: None,
        }
    );
    assert_eq!(needs_argument, Action::Nothing);
}

#[test]
fn r22_a_row_with_an_argument_has_no_completion_so_that_tab_keeps_the_argument() {
    let home = TempHome::new();
    let engine = home.engine();
    let shortcuts = [google(), jira()];

    let keyword = search_with(&engine, "jira 12", &Settings::default(), &shortcuts);
    let fallback = search_with(&engine, "zzq rust", &Settings::default(), &shortcuts);

    assert_eq!(titles(&keyword), ["Jira"]);
    assert_eq!(keyword.rows[0].completion, None);
    assert_eq!(titles(&fallback), ["Google"]);
    assert_eq!(fallback.rows[0].completion, None);
}

#[test]
fn r22_the_completion_without_a_search_is_the_completion_of_the_first_row() {
    let home = TempHome::new();
    let engine = home.engine();
    let shortcuts = [shortcut("GitHub", "gh"), google(), jira()];

    for query in ["ji", "JIRA", " ji ", "g", "jira 12", "zzq", "~/", "/", " "] {
        let results = search_with(&engine, query, &Settings::default(), &shortcuts);
        let of_first_row = results.rows.first().and_then(|row| row.completion.clone());

        assert_eq!(
            engine.completion(query, &shortcuts),
            of_first_row,
            "{query:?}"
        );
    }
}
