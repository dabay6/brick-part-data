//! CHK-9, CHK-13, CHK-15 and PGE-2: the review sample holds every part on the reference lists and with a
//! stale reference, every one given new points by hand or whose points by hand are stale, 60 parts
//! at random, up to 40 whose shape changed, up to 20 of each of the run
//! report's lists, up to 10 converted by each of KND-1's items, and up to 20 with new or changed tube
//! points and 10 with only those, picked the same way again for the same version.

use brick_part_data::checks::sample::{
    CHANGED, CONVERTED, Candidates, LISTED, ONLY_TUBES, RANDOM, Sampled, TUBES, pick, why,
};
use brick_part_data::tables::names::Item;

fn names(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|at| format!("{prefix}{at}")).collect()
}

fn with(sample: &[Sampled], reason: &str) -> Vec<String> {
    sample
        .iter()
        .filter(|part| part.why.iter().any(|why| why == reason))
        .map(|part| part.name.clone())
        .collect()
}

fn many() -> Candidates {
    Candidates {
        shapes: names("s", 500),
        references: names("r", 3),
        changed: names("c", 100),
        stale: names("t", 30),
        by_hand: names("h", 30),
        by_hand_stale: names("k", 30),
        suspect: names("g", 50),
        off_part: names("o", 50),
        updated: names("u", 50),
        prints: names("p", 50),
        converted: [
            (Item::Obsolete, names("x", 50)),
            (Item::RenameTarget, names("y", 50)),
            (Item::PrintedOnly, names("z", 50)),
        ]
        .into(),
        tubes: names("b", 50),
        only_tubes: names("a", 50),
    }
}

#[test]
fn takes_every_reference_and_stale_part_and_at_most_its_share_of_the_rest() {
    let sample = pick("1.2.0", &many());
    assert_eq!(with(&sample, why::REFERENCE), names("r", 3));
    assert_eq!(with(&sample, why::STALE).len(), 30);
    assert_eq!(with(&sample, why::BY_HAND).len(), 30);
    assert_eq!(with(&sample, why::BY_HAND_STALE).len(), 30);
    assert_eq!(with(&sample, why::RANDOM).len(), RANDOM);
    assert_eq!(with(&sample, why::CHANGED).len(), CHANGED);
    for reason in [why::SUSPECT, why::OFF_PART, why::UPDATED, why::PRINT] {
        assert_eq!(with(&sample, reason).len(), LISTED, "{reason}");
    }
    for (reason, prefix) in [
        (why::OBSOLETE, "x"),
        (why::RENAME_TARGET, "y"),
        (why::PRINTED_ONLY, "z"),
    ] {
        let picked = with(&sample, reason);
        assert_eq!(picked.len(), CONVERTED, "{reason}");
        assert!(picked.iter().all(|name| name.starts_with(prefix)), "{picked:?}");
    }
    assert_eq!((TUBES, ONLY_TUBES), (20, 10));
    let tubes = with(&sample, why::TUBES);
    assert_eq!(tubes.len(), TUBES);
    assert!(tubes.iter().all(|name| name.starts_with('b')), "{tubes:?}");
    let only = with(&sample, why::ONLY_TUBES);
    assert_eq!(only.len(), ONLY_TUBES);
    assert!(only.iter().all(|name| name.starts_with('a')), "{only:?}");
    assert_eq!(
        sample.len(),
        3 + 3 * 30 + RANDOM + CHANGED + 4 * LISTED + 3 * CONVERTED + TUBES + ONLY_TUBES
    );
}

#[test]
fn takes_every_part_of_a_list_shorter_than_its_share() {
    let candidates = Candidates {
        shapes: names("s", 5),
        changed: names("c", 2),
        suspect: names("g", 1),
        ..Candidates::default()
    };
    let sample = pick("1.0.0", &candidates);
    assert_eq!(with(&sample, why::RANDOM), names("s", 5));
    assert_eq!(with(&sample, why::CHANGED), names("c", 2));
    assert_eq!(with(&sample, why::SUSPECT), ["g0"]);
}

#[test]
fn picks_the_same_parts_for_the_same_version_and_others_for_another() {
    let candidates = many();
    assert_eq!(pick("1.2.0", &candidates), pick("1.2.0", &candidates));
    assert_ne!(
        with(&pick("1.2.0", &candidates), why::RANDOM),
        with(&pick("1.2.1", &candidates), why::RANDOM)
    );
    for reason in [why::TUBES, why::ONLY_TUBES] {
        assert_ne!(
            with(&pick("1.2.0", &candidates), reason),
            with(&pick("1.2.1", &candidates), reason),
            "{reason}"
        );
    }
}

#[test]
fn gives_a_part_with_only_tube_points_both_reasons_when_both_groups_pick_it() {
    let candidates = Candidates {
        tubes: vec!["3022".to_owned(), "4070".to_owned()],
        only_tubes: vec!["4070".to_owned()],
        ..Candidates::default()
    };
    assert_eq!(
        pick("2.0.2", &candidates),
        [
            Sampled {
                name: "3022".to_owned(),
                why: vec![why::TUBES.to_owned()],
            },
            Sampled {
                name: "4070".to_owned(),
                why: vec![why::TUBES.to_owned(), why::ONLY_TUBES.to_owned()],
            },
        ]
    );
}

#[test]
fn lists_a_part_once_by_name_with_every_reason() {
    let candidates = Candidates {
        shapes: vec!["3001".to_owned(), "3003".to_owned()],
        references: vec!["3003".to_owned()],
        suspect: vec!["3003".to_owned()],
        ..Candidates::default()
    };
    assert_eq!(
        pick("1.0.0", &candidates),
        [
            Sampled {
                name: "3001".to_owned(),
                why: vec![why::RANDOM.to_owned()],
            },
            Sampled {
                name: "3003".to_owned(),
                why: vec![
                    why::REFERENCE.to_owned(),
                    why::RANDOM.to_owned(),
                    why::SUSPECT.to_owned()
                ],
            },
        ]
    );
}
