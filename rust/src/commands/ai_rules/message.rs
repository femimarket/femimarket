use super::*;
pub(super) fn message(
    edit_room: bool,
    rules: Option<&str>,
    travel: Option<&str>,
    conversation: &str,
) -> Result<serde_json::Value, &'static str> {
    let mut rules_block_bytes = [0u8; MAX_TEXT_BYTES + 64];
    let mut rules_block = Written {
        bytes: &mut rules_block_bytes,
        len: 0,
    };
    match rules {
        Some(text) => write!(rules_block, "The rules file as it stands now:\n{}", text)
            .map_err(|_| OVERFLOW)?,
        None => rules_block
            .write_str("There is no rules file yet.")
            .map_err(|_| OVERFLOW)?,
    }
    let mut travel_block_bytes = [0u8; MAX_TEXT_BYTES + 64];
    let mut travel_block = Written {
        bytes: &mut travel_block_bytes,
        len: 0,
    };
    match travel {
        Some(text) => write!(travel_block, "The travel file as it stands now:\n{}", text)
            .map_err(|_| OVERFLOW)?,
        None => travel_block
            .write_str("There is no travel file yet.")
            .map_err(|_| OVERFLOW)?,
    }
    let mut facts_bytes = [0u8; 2 * MAX_TEXT_BYTES + 512];
    let mut facts = Written {
        bytes: &mut facts_bytes,
        len: 0,
    };
    write!(
        facts,
        "Today is {} (UTC).\n",
        chrono::Utc::now().format("%A %Y-%m-%d")
    )
    .map_err(|_| OVERFLOW)?;
    people(edit_room, rules, &mut facts)?;
    match conversation.is_empty() {
        false => {
            write!(
                facts,
                "\nThe conversation so far, oldest line first. Answer its last Manager line.\n{}",
                conversation
            )
                .map_err(|_| OVERFLOW)?
        }
        true => {
            facts
                .write_str(
                    "\nThe manager has not said anything yet. Open the conversation: say what you do in two sentences and ask what the provider is called.",
                )
                .map_err(|_| OVERFLOW)?
        }
    }
    Ok(match edit_room {
        true => {
            serde_json::json!(
                [{ "role" : "user", "content" : [{ "type" : "text", "text" : facts
                .text(), "cache_control" : { "type" : "ephemeral" } }] }]
            )
        }
        false => {
            serde_json::json!(
                [{ "role" : "user", "content" : [{ "type" : "text", "text" :
                rules_block.text() }, { "type" : "text", "text" : travel_block.text()
                }, { "type" : "text", "text" : facts.text(), "cache_control" : {
                "type" : "ephemeral" } },] }]
            )
        }
    })
}
