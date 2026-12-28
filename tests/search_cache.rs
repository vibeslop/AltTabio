use alttabio::switcher::{SwitchTask, SwitcherSession, SwitcherSessionSettings};

fn session() -> SwitcherSession {
    let mut session = SwitcherSession::new(SwitcherSessionSettings {
        typed_search: true,
        release_alt_switches: true,
    });
    session.open(
        [
            SwitchTask::new(1, 101, "İstanbul — ΟΣ", "Explorer"),
            SwitchTask::new(2, 201, "Документы", "Code"),
            SwitchTask::new(33, 301, "上海", "Excel"),
        ],
        None,
    );
    session
}

fn visible_handles(session: &SwitcherSession) -> Vec<isize> {
    session
        .switcher()
        .positioned_visible_tasks()
        .map(|(_, task)| task.window_handle)
        .collect()
}

#[test]
fn repeated_queries_preserve_unicode_lowercasing_and_field_boundaries() {
    let mut session = session();
    for (query, expected) in [
        ("  EXPLORER ", &[101][..]),
        ("док", &[201]),
        ("3", &[301]),
        ("ος", &[101]),
        ("οσ", &[]),
        ("i\u{307}s", &[101]),
        ("海", &[301]),
        ("ςex", &[]),
        ("ς ex", &[]),
        ("2док", &[]),
        ("2\nдок", &[]),
        (" \n ", &[101, 201, 301]),
    ] {
        session.clear_filter();
        session.replace_filter_selection(query);
        assert_eq!(visible_handles(&session), expected, "{query:?}");
    }
}

#[test]
fn refresh_and_reopen_use_current_metadata_even_when_handles_are_reused() {
    let mut session = session();
    session.replace_filter_selection("code");
    assert_eq!(visible_handles(&session), [201]);

    session.refresh_tasks([
        SwitchTask::new(1, 101, "Source Code", "Editor"),
        SwitchTask::new(2, 301, "上海", "Excel"),
        SwitchTask::new(3, 201, "Draft", "Editor"),
    ]);
    assert_eq!(visible_handles(&session), [101]);
    session.clear_filter();
    session.replace_filter_selection("2");
    assert_eq!(visible_handles(&session), [301]);

    session.refresh_tasks([SwitchTask::new(1, 301, "Draft", "Editor")]);
    assert_eq!(session.switcher().visible_task_count(), 0);
    assert!(session.switcher().selected_task().is_none());
    session.hide();
    session.open([SwitchTask::new(1, 301, "Document", "Code")], None);
    session.replace_filter_selection("code");
    assert_eq!(visible_handles(&session), [301]);
}
