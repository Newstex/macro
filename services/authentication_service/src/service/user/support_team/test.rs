use super::*;

fn user_id(email: &str) -> MacroUserIdStr<'static> {
    MacroUserIdStr::try_from_email(email).unwrap()
}

#[test]
fn unset_config_means_no_support_channel() {
    assert_eq!(SupportTeam::from_config(None, None).unwrap(), None);
    assert_eq!(SupportTeam::from_config(Some(""), None).unwrap(), None);
    assert_eq!(
        SupportTeam::from_config(Some("  "), Some("  ")).unwrap(),
        None
    );
}

#[test]
fn parses_a_host_and_labelled_members() {
    let team = SupportTeam::from_config(
        Some("julia@macro.com:julia"),
        Some("jacob@macro.com:ceo, teo@macro.com:cto"),
    )
    .unwrap()
    .unwrap();

    assert_eq!(team.host.user_id, user_id("julia@macro.com"));
    assert_eq!(team.host.label.as_deref(), Some("julia"));
    assert_eq!(
        team.members
            .iter()
            .map(|m| (m.user_id.clone(), m.label.clone()))
            .collect::<Vec<_>>(),
        vec![
            (user_id("jacob@macro.com"), Some("ceo".to_string())),
            (user_id("teo@macro.com"), Some("cto".to_string())),
        ]
    );
    assert_eq!(
        team.participants(),
        [
            user_id("julia@macro.com"),
            user_id("jacob@macro.com"),
            user_id("teo@macro.com"),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn labels_are_optional() {
    let team = SupportTeam::from_config(Some("host@example.com"), Some("a@example.com,"))
        .unwrap()
        .unwrap();

    assert_eq!(team.host.label, None);
    assert_eq!(team.members.len(), 1);
    assert_eq!(team.members[0].label, None);
}

#[test]
fn a_host_alone_is_a_team() {
    let team = SupportTeam::from_config(Some("host@example.com"), None)
        .unwrap()
        .unwrap();

    assert!(team.members.is_empty());
    assert_eq!(
        team.participants(),
        [user_id("host@example.com")].into_iter().collect()
    );
}

#[test]
fn members_without_a_host_is_a_misconfiguration() {
    let error = SupportTeam::from_config(None, Some("jacob@macro.com:ceo")).unwrap_err();

    assert_eq!(
        error.downcast_current_context::<SupportTeamConfigError>(),
        Some(&SupportTeamConfigError::MissingHost)
    );
}

#[test]
fn rejects_an_invalid_email() {
    let error = SupportTeam::from_config(Some("not-an-email"), None).unwrap_err();

    assert!(format!("{error:?}").contains("invalid support team email"));
}
