use crate::domain::review_comment::comment_author::CommentAuthor;

/// A GitHub account that reviewed or commented a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub login: String,
    /// GitHub says the account is a bot.
    pub bot: bool,
}

impl Account {
    /// A bot if GitHub says so, its login says so (`…[bot]`), or the
    /// project lists it in `bots`.
    pub fn is_bot(&self, bots: &[String]) -> bool {
        self.bot || self.login.ends_with("[bot]") || bots.contains(&self.login)
    }

    /// The author this account is, a bot as `is_bot` says.
    pub fn author(&self, bots: &[String]) -> CommentAuthor {
        CommentAuthor {
            login: self.login.clone(),
            bot: self.is_bot(bots),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_tell_a_bot_from_its_github_type_login_and_the_configured_list() {
        let account = |login: &str, bot: bool| Account {
            login: login.to_string(),
            bot,
        };
        let bots = ["coderabbit".to_string()];

        let read = [
            account("coderabbit", false),
            account("dependabot[bot]", false),
            account("renovate", true),
            account("alice", false),
        ]
        .map(|account| account.is_bot(&bots));

        assert_eq!(read, [true, true, true, false]);
    }

    #[test]
    fn it_should_be_the_author_it_is() {
        let account = Account {
            login: "coderabbit".to_string(),
            bot: false,
        };

        assert_eq!(
            account.author(&["coderabbit".to_string()]),
            CommentAuthor {
                login: "coderabbit".to_string(),
                bot: true,
            }
        );
    }
}
