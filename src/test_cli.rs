use uuid::Uuid;

use crate::cli::{parse_edit_targets, parse_path_arg, EditAction, EditTarget, EditTargetArg};

fn unique_name() -> String {
    Uuid::new_v4().to_string()
}

#[test]
fn nonexistent_path_with_existing_parent_does_not_create_file() -> anyhow::Result<()> {
    let file_path = std::env::temp_dir().join(unique_name());

    let action = parse_path_arg(file_path.to_string_lossy().to_string())?;

    assert!(matches!(action, EditAction::Open(_)));
    assert!(!file_path.exists());

    Ok(())
}

#[test]
fn nonexistent_path_with_nonexistent_parent_returns_missing_parent() -> anyhow::Result<()> {
    let parent = std::env::temp_dir().join(unique_name());
    let file_path = parent.join(unique_name());

    let action = parse_path_arg(file_path.to_string_lossy().to_string())?;

    assert!(matches!(
        action,
        EditAction::MissingParentDirectory { parent: ref p } if p == &parent
    ));
    Ok(())
}

fn targets(args: &[&str]) -> Vec<EditTargetArg> {
    args.iter()
        .map(|arg| {
            let Ok(target) = arg.parse();
            target
        })
        .collect()
}

#[test]
fn line_argument_before_path_is_parsed_as_zero_based_line_index() -> anyhow::Result<()> {
    let expected_path = "src/main.rs";
    let actual = parse_edit_targets(targets(&["+42", expected_path]))?;
    assert_eq!(
        actual,
        EditTarget {
            path: Some(expected_path.to_string()),
            line_index: Some(41),
        }
    );
    Ok(())
}

#[test]
fn line_argument_after_path_is_parsed() -> anyhow::Result<()> {
    let expected_path = "src/main.rs";
    let actual = parse_edit_targets(targets(&[expected_path, "+7"]))?;
    assert_eq!(
        actual,
        EditTarget {
            path: Some(expected_path.to_string()),
            line_index: Some(6),
        }
    );
    Ok(())
}

#[test]
fn line_zero_is_treated_as_first_line() -> anyhow::Result<()> {
    let actual = parse_edit_targets(targets(&["+0", "file"]))?;
    assert_eq!(actual.line_index, Some(0));
    Ok(())
}

#[test]
fn plus_prefixed_non_number_is_treated_as_path() -> anyhow::Result<()> {
    let expected_path = "+notes.md";
    let actual = parse_edit_targets(targets(&[expected_path]))?;
    assert_eq!(
        actual,
        EditTarget {
            path: Some(expected_path.to_string()),
            line_index: None,
        }
    );
    Ok(())
}

#[test]
fn plus_followed_by_anything_other_than_only_digits_is_treated_as_path() -> anyhow::Result<()> {
    ["++5", "+-5", "+", "+5a", "+ 5"]
        .into_iter()
        .try_for_each(|expected_path| {
            let actual = parse_edit_targets(targets(&[expected_path]))?;
            assert_eq!(
                actual,
                EditTarget {
                    path: Some(expected_path.to_string()),
                    line_index: None,
                },
                "{expected_path:?} should be a path"
            );
            Ok(())
        })
}

#[test]
fn line_number_too_large_for_usize_is_still_a_line() -> anyhow::Result<()> {
    let expected_line_index = usize::MAX - 1;
    let actual = parse_edit_targets(targets(&["+99999999999999999999999999"]))?;
    assert_eq!(actual.line_index, Some(expected_line_index));
    Ok(())
}

#[test]
fn two_paths_are_rejected() {
    assert!(parse_edit_targets(targets(&["a", "b"])).is_err());
}

#[test]
fn last_line_argument_wins() -> anyhow::Result<()> {
    let expected_path = "src/main.rs";
    let actual = parse_edit_targets(targets(&["+1", expected_path, "+3"]))?;
    assert_eq!(
        actual,
        EditTarget {
            path: Some(expected_path.to_string()),
            line_index: Some(2),
        }
    );
    Ok(())
}
