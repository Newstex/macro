use std::future::Future;

use channels::domain::{
    models::{PostMessageNotificationPolicy, PostMessageRequest, Sender, SimpleMention},
    ports::ChannelService,
};
use macro_user_id::user_id::MacroUserIdStr;
use mention_utils::serialize::user_mention;
use rootcause::{Report, prelude::ResultExt};
use uuid::Uuid;

use super::support_team::{SupportMember, SupportTeam};

#[cfg(test)]
mod test;

/// The channel operation required to post a new user's welcome messages.
pub trait SupportChannelMessageGateway: Send + Sync + 'static {
    /// Post a welcome message.
    fn post_message(
        &self,
        actor: Sender,
        channel_id: Uuid,
        request: PostMessageRequest,
    ) -> impl Future<Output = Result<(), Report>> + Send;
}

impl<T> SupportChannelMessageGateway for T
where
    T: ChannelService,
{
    async fn post_message(
        &self,
        actor: Sender,
        channel_id: Uuid,
        request: PostMessageRequest,
    ) -> Result<(), Report> {
        ChannelService::post_message(self, actor, channel_id, request)
            .await
            .context("failed to post Macro support welcome message")?;

        Ok(())
    }
}

/// `me (julia)` for the host, `<mention> (ceo)` for everyone else — the label is
/// omitted entirely when the deployment did not configure one.
fn labelled(rendered: String, member: &SupportMember) -> String {
    match &member.label {
        Some(label) => format!("{rendered} ({label})"),
        None => rendered,
    }
}

/// Post the support host's welcome message in a newly created support channel.
///
/// `team` is the configured [`SupportTeam`] (see that module for why it is
/// configuration rather than constants); its host is the sender, and its other
/// members are named in the copy.
pub async fn post_support_channel_welcome(
    gateway: &impl SupportChannelMessageGateway,
    channel_id: &str,
    new_user: MacroUserIdStr<'static>,
    team: &SupportTeam,
) -> Result<(), Report> {
    let channel_id =
        Uuid::parse_str(channel_id).context("support channel returned an invalid id")?;

    let new_user_mention = user_mention(&new_user)?;

    // "<jacob> (ceo) and <teo> (cto) and me (julia)"
    let mut parties = Vec::with_capacity(team.members.len() + 1);
    for member in &team.members {
        parties.push(labelled(user_mention(&member.user_id)?, member));
    }
    parties.push(labelled("me".to_string(), &team.host));
    let parties = parties.join(" and ");

    let welcome = format!(
        "Hey {new_user_mention},\n\
\n\
Welcome to Macro, we're excited for you to try it out.\n\
\n\
This is your own personal support Channel, with {parties}.\n\
\n\
If you have any feedback or find any bugs let us know here.",
    );
    // Keep the other support members visually mentioned without tracking them:
    // tracked mentions would notify them on every signup. The host is the
    // sender, so the channel notification policy excludes them automatically.
    let mentions = [&new_user].into_iter().map(SimpleMention::user).collect();

    gateway
        .post_message(
            Sender::new_from_user(team.host.user_id.clone()),
            channel_id,
            PostMessageRequest {
                content: welcome,
                mentions,
                thread_id: None,
                attachments: Vec::new(),
                nonce: None,
                notification_policy: PostMessageNotificationPolicy::MentionsOnly,
                triggered_by: None,
            },
        )
        .await?;

    Ok(())
}
