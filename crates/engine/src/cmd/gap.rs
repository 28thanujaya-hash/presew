//! Ribbon commands that have no nearby editor yet: speech, a local video link,
//! help notices, and master-document subdocuments.

use serde_json::{Value, json};

use crate::{CmdResult, CommandSpec, Session, p};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("tools.dictate", "Dictate", "Home › Voice", |s, _| {
            s.status = "Speech recognition is not in this app.".into();
            Ok(json!({"available": false}))
        })
        .pure(),
        CommandSpec::new("insert.video", "Online Video", "Insert › Media", video).params(r#"{"path"?: string (a video file on this computer)}"#),
        CommandSpec::new("tools.notice", "Notice", "Help", notice).params(r#"{"topic"?: "support|feedback|training|mobile|whatsNew"}"#).pure(),
        CommandSpec::new("outline.subdocuments", "Subdocuments", "Outlining › Master Document", subdocuments)
            .params(r#"{"show"?: bool}"#)
            .pure(),
    ]
}

fn video(s: &mut Session, v: &Value) -> CmdResult {
    let Some(path) = p::str(v, "path").filter(|t| !t.is_empty()) else {
        s.status = "Online video is not in this app. Pass a file path to insert a local video link.".into();
        return Ok(json!({"online": false}));
    };
    super::paste::insert_text(s, &format!("[video] {path}"))?;
    Ok(json!({"path": path}))
}

fn notice(s: &mut Session, v: &Value) -> CmdResult {
    let topic = p::str(v, "topic").unwrap_or("support");
    s.status = match topic {
        "feedback" => "Feedback is not in this app.",
        "training" => "Training is not in this app.",
        "mobile" => "The mobile app is not part of PreseW.",
        "whatsNew" => "What's new: chart layout, picture effects, and the remaining Word ribbon commands.",
        _ => "Contact support is not in this app.",
    }
    .into();
    Ok(json!({"topic": topic}))
}

fn subdocuments(s: &mut Session, v: &Value) -> CmdResult {
    let show = p::bool(v, "show").unwrap_or(true);
    s.status = if show {
        "Master documents are not in this app. Subdocuments stay in this file.".into()
    } else {
        "Collapse Subdocuments is not in this app. Use Outline collapse for headings.".into()
    };
    Ok(json!({"show": show}))
}
