//! The deployment's support team: the accounts added to every new user's
//! support channel, and the one that greets them there.
//!
//! Configured rather than compiled in. `SUPPORT_CHANNEL_HOST` and
//! `SUPPORT_CHANNEL_MEMBERS` are both optional, and unset — the default, and
//! what a self-hosted deployment gets — means no support channel is created at
//! all. That default matters: Macro user ids are derived from the email address
//! (`macro|<email>`, see [`MacroUserIdStr::try_from_email`]), so seeding a
//! hardcoded `@macro.com` address into a fork's channels hands whoever controls
//! that address on that instance a membership in every user's private support
//! channel.
//!
//! Entry format is `email` or `email:label`, comma separated. The label is the
//! parenthetical shown in the welcome message (`… (ceo)`); it is display copy
//! only and never affects permissions.

use std::collections::HashSet;

use macro_user_id::user_id::MacroUserIdStr;
use rootcause::{Report, prelude::ResultExt as _};

#[cfg(test)]
mod test;

/// A support-team configuration that cannot be resolved.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SupportTeamConfigError {
    /// Members were configured without anyone to greet the new user.
    #[error(
        "SUPPORT_CHANNEL_MEMBERS is set without SUPPORT_CHANNEL_HOST; the host posts the \
         welcome message, so it is required"
    )]
    MissingHost,
}

/// One configured support-team account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportMember {
    /// The member's Macro user id, derived from the configured email.
    pub user_id: MacroUserIdStr<'static>,
    /// Parenthetical shown after the member's mention in the welcome message.
    pub label: Option<String>,
}

impl SupportMember {
    /// Parse a single `email` / `email:label` entry.
    ///
    /// Splits on the LAST colon so an entry stays parseable even though the
    /// email itself may not contain one — a leading/trailing empty label is
    /// treated as absent.
    fn parse(entry: &str) -> Result<Self, Report> {
        let entry = entry.trim();
        let (email, label) = match entry.rsplit_once(':') {
            Some((email, label)) => (email.trim(), Some(label.trim())),
            None => (entry, None),
        };

        let user_id = MacroUserIdStr::try_from_email(email)
            .context_with(|| format!("invalid support team email: {email}"))?;

        Ok(Self {
            user_id,
            label: label.filter(|l| !l.is_empty()).map(str::to_string),
        })
    }
}

/// The support team for this deployment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportTeam {
    /// Posts the welcome message, and is a channel participant.
    pub host: SupportMember,
    /// Additional participants, mentioned (untracked) in the welcome message.
    pub members: Vec<SupportMember>,
}

impl SupportTeam {
    /// Resolve the configured team, or `None` when support channels are turned
    /// off for this deployment.
    ///
    /// A host is what makes a team: the welcome message has to be posted by
    /// someone. Members configured without a host is a misconfiguration rather
    /// than a silent "off" — the caller surfaces it at startup.
    pub fn from_config(host: Option<&str>, members: Option<&str>) -> Result<Option<Self>, Report> {
        let host = host.map(str::trim).filter(|h| !h.is_empty());
        let members = members.map(str::trim).filter(|m| !m.is_empty());

        let Some(host) = host else {
            if members.is_some() {
                return Err(Report::new(SupportTeamConfigError::MissingHost).into());
            }
            return Ok(None);
        };

        let host = SupportMember::parse(host)?;
        let members = members
            .map(|members| {
                members
                    .split(',')
                    .filter(|entry| !entry.trim().is_empty())
                    .map(SupportMember::parse)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();

        Ok(Some(Self { host, members }))
    }

    /// Everyone who should be a participant of a new support channel.
    pub fn participants(&self) -> HashSet<MacroUserIdStr<'static>> {
        std::iter::once(self.host.user_id.clone())
            .chain(self.members.iter().map(|m| m.user_id.clone()))
            .collect()
    }
}
