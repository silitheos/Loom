use super::{
    loom_drag_offer, loom_drop_follow, loom_drop_removed, loom_drop_target, loom_text_service,
};
use loom_runtime::controls::{
    keyboard::{COMMAND, OPTION},
    text_drop::{Action, DragOffer, Offer, Target},
};

#[test]
fn only_a_place_within_the_dragged_text_is_inside() {
    let offer = Offer::local(0);
    let inside: Vec<usize> = (3..=8)
        .filter(|&i| !loom_drop_target(i, 4, 3, true, offer, 0).caret)
        .collect();
    assert_eq!(inside, [5, 6]);
    assert_eq!(loom_drop_target(5, 4, 3, true, offer, 0), Target::default());
    assert_eq!(loom_drop_target(5, -1, 0, true, offer, 0), Target::default());
    assert_eq!(
        loom_drop_target(5, -1, 0, false, offer, 0),
        Target {
            caret: true,
            action: Action::Copy
        }
    );
}

#[test]
fn text_moves_within_its_editor_and_is_copied_from_elsewhere() {
    let action = |copy, movable, generic, same, modifiers| {
        let offer = Offer {
            copy,
            movable,
            generic,
        };
        let target = loom_drop_target(0, 4, 3, same, offer, modifiers);
        assert!(target.caret);
        target.action as u8
    };
    assert_eq!(action(true, true, false, true, 0), 2);
    assert_eq!(action(true, true, false, false, 0), 1);
    assert_eq!(action(true, false, false, true, 0), 1);
    assert_eq!(action(false, false, true, false, 0), 3);
    assert_eq!(action(false, true, false, false, 0), 0);
    for modifier in [OPTION, COMMAND, OPTION | COMMAND] {
        assert_eq!(action(true, true, false, true, modifier), 1);
    }
}

#[test]
fn the_dragged_text_goes_away_only_when_it_was_moved() {
    assert!(loom_drop_removed(4, 3, true, 7));
    assert!(!loom_drop_removed(4, 3, false, 7));
    assert!(!loom_drop_removed(4, 3, true, 6));
}

#[test]
fn a_read_only_editor_offers_only_a_copy() {
    let offer = |copy, movable, delete| DragOffer {
        copy,
        movable,
        delete,
    };
    assert_eq!(loom_drag_offer(true, true), offer(true, true, false));
    assert_eq!(loom_drag_offer(false, true), offer(true, false, true));
    assert_eq!(loom_drag_offer(true, false), offer(true, false, false));
    assert_eq!(loom_drag_offer(false, false), offer(true, false, false));
}

#[test]
fn dragged_text_follows_edits_around_it_and_is_lost_when_edited() {
    let start = |location, length, delta| loom_drop_follow(4, 3, location, length, delta);
    assert_eq!(start(0, 2, 2), 6);
    assert_eq!(start(1, 0, -2), 2);
    assert_eq!(start(4, 1, 1), 5);
    assert_eq!(start(7, 5, 5), 4);
    assert!(start(5, 1, 1) < 0);
    assert!(start(3, 1, -1) < 0);
}

#[test]
fn a_service_needs_a_selection_to_send_and_an_editor_to_return() {
    assert!(!loom_text_service(false, false, false, false, true, true));
    assert!(loom_text_service(true, true, false, false, true, false));
    assert!(!loom_text_service(true, true, false, false, false, true));
    assert!(!loom_text_service(true, false, false, false, true, true));
    assert!(loom_text_service(false, false, true, true, false, true));
    assert!(!loom_text_service(false, false, true, true, true, false));
    assert!(!loom_text_service(true, true, true, false, true, true));
    assert!(loom_text_service(true, true, true, true, true, true));
}
