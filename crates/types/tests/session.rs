//! Acceptance tests of the session record: where a session comes from and who its parent is.
#![allow(non_snake_case)] // criterion IDs in test names

use types::{ProjectId, SessionId, SessionOrigin, SessionRecord};

#[test]
fn E01_C11_user_session_has_no_parent() {
    let session = SessionRecord::new(SessionId(1), ProjectId(1), SessionOrigin::User);

    assert_eq!(session.origin, SessionOrigin::User);
    assert_eq!(session.parent(), None);
}

#[test]
fn E01_C11_scheduled_session_has_no_parent() {
    let session = SessionRecord::new(SessionId(2), ProjectId(1), SessionOrigin::Scheduled);

    assert_eq!(session.origin, SessionOrigin::Scheduled);
    assert_eq!(session.parent(), None);
}

#[test]
fn E01_C11_child_session_names_its_parent() {
    let origin = SessionOrigin::Child {
        parent: SessionId(1),
    };
    let session = SessionRecord::new(SessionId(3), ProjectId(1), origin);

    assert_eq!(session.origin, origin);
    assert_eq!(session.parent(), Some(SessionId(1)));
}

#[test]
fn E01_C11_origin_and_parent_survive_write_and_read() {
    for origin in [
        SessionOrigin::User,
        SessionOrigin::Scheduled,
        SessionOrigin::Child {
            parent: SessionId(9),
        },
    ] {
        let before = SessionRecord::new(SessionId(4), ProjectId(2), origin);

        let after: SessionRecord =
            serde_json::from_str(&serde_json::to_string(&before).unwrap()).unwrap();

        assert_eq!(after, before);
        assert_eq!(after.parent(), before.parent());
    }
}
