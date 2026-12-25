//! Operations of the family `zone-names` (`spec/PROTOCOL.md`, section 4.11). The adapter turns the
//! typed arguments into library arguments and the library answers into JSON.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::zone::context::ZoneContext;
use ricemath_datelogic::zone::data;
use ricemath_datelogic::zone::names::{Arg, Item, Resolution, SetOutcome};
use std::path::PathBuf;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("zone-names.session", session as Handler)];

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn arg_of(json: &Json) -> Arg {
    match json {
        Json::Text(t) => Arg::Text(t.clone()),
        Json::Null => Arg::Null,
        Json::List(items) => {
            let numbers: Option<Vec<i64>> = items
                .iter()
                .map(|i| match i {
                    Json::Int(n) => Some(*n),
                    _ => None,
                })
                .collect();
            numbers.map_or(Arg::Other, Arg::Numbers)
        }
        _ => Arg::Other,
    }
}

fn kind_only(kind: &str, value: Json) -> Json {
    Json::Object(vec![
        member("kind", Json::Text(kind.to_owned())),
        member("value", value),
    ])
}

fn resolution(all: bool, result: Resolution) -> Json {
    match result {
        Resolution::Unrecognized => kind_only("unrecognized request", Json::Null),
        Resolution::Zones(zones) if all => Json::Object(vec![
            member("kind", Json::Text("matching zones".to_owned())),
            member(
                "values",
                Json::List(zones.into_iter().map(Json::Text).collect()),
            ),
        ]),
        Resolution::Zones(zones) => match zones.into_iter().next() {
            Some(zone) => kind_only("first matching zone", Json::Text(zone)),
            None => kind_only("no matching zone", Json::Text(String::new())),
        },
    }
}

fn set_outcome(result: SetOutcome) -> Json {
    match result {
        SetOutcome::Accepted => Json::Object(vec![
            member("kind", Json::Text("accepted".to_owned())),
            member("result", Json::List(Vec::new())),
        ]),
        SetOutcome::ResetAccepted => Json::Object(vec![
            member("kind", Json::Text("reset accepted".to_owned())),
            member("result", Json::List(vec![Json::Int(0)])),
        ]),
        SetOutcome::Rejected { code, reason, item } => {
            let mut list = vec![Json::Int(code)];
            match item {
                Item::None => {}
                Item::Text(t) => list.push(Json::Text(t)),
                Item::Null => list.push(Json::Null),
            }
            Json::Object(vec![
                member("kind", Json::Text("rejected".to_owned())),
                member("reason", Json::Text(reason.to_owned())),
                member("result", Json::List(list)),
            ])
        }
    }
}

fn alias_outcome(accepted: bool) -> Json {
    let (kind, status) = if accepted {
        ("accepted", 0)
    } else {
        ("rejected", 1)
    };
    Json::Object(vec![
        member("kind", Json::Text(kind.to_owned())),
        member("status", Json::Int(status)),
    ])
}

/// The private folder of a session: made when a request needs it, removed at the end.
struct Folder(Option<PathBuf>);

impl Folder {
    fn path(&mut self) -> Option<PathBuf> {
        if self.0.is_none() {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let dir =
                std::env::temp_dir().join(format!("datelogic-zone-{}-{stamp}", std::process::id()));
            std::fs::create_dir_all(&dir).ok()?;
            self.0 = Some(dir);
        }
        self.0.clone()
    }

    fn expand(&mut self, text: &str) -> String {
        if text.contains("@dir") {
            let dir = self.path().map(|p| p.to_string_lossy().into_owned());
            text.replace("@dir", dir.as_deref().unwrap_or("@dir"))
        } else {
            text.to_owned()
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Some(dir) = &self.0 {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

fn texts(json: Option<&Json>) -> Vec<String> {
    json.and_then(Json::as_list)
        .unwrap_or(&[])
        .iter()
        .map(|j| match j {
            Json::Text(t) => t.clone(),
            Json::Int(n) => n.to_string(),
            _ => String::new(),
        })
        .collect()
}

fn applied() -> Json {
    Json::Object(vec![member("kind", Json::Text("applied".to_owned()))])
}

/// The file operations of a scenario, in the private folder.
fn file_action(folder: &mut Folder, operation: &str, words: &[String]) -> Option<Json> {
    let dir = folder.path()?;
    let name = words.first()?;
    let path = dir.join(name);
    match operation {
        "write file" => {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut body = words[1..].join("\n");
            body.push('\n');
            let _ = std::fs::write(&path, body);
        }
        "link file" => {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(dir.join(words.get(1)?), &path);
        }
        _ => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000));
            }
        }
    }
    Some(applied())
}

fn action(service: &mut ZoneContext, folder: &mut Folder, action: &Json) -> Option<Json> {
    let operation = action.get("operation").and_then(Json::as_text)?;
    let args: Vec<Arg> = action
        .get("typed arguments")
        .and_then(Json::as_list)
        .unwrap_or(&[])
        .iter()
        .map(arg_of)
        .collect();
    let words = texts(action.get("typed arguments"));
    Some(match operation {
        "set environment" => {
            service.set_environment(words.first()?, words.get(1)?);
            applied()
        }
        "write file" | "link file" | "restrict file" => {
            return file_action(folder, operation, &words);
        }
        "discovery methods" => {
            let expanded: Vec<String> = words.iter().map(|w| folder.expand(w)).collect();
            let _ = service.set_discovery_methods(&expanded);
            applied()
        }
        "current zone" => {
            let again = words.first().is_some_and(|w| w == "1");
            let zone = service.current_zone(again).map_or(Json::Null, Json::Text);
            Json::Object(vec![
                member("kind", Json::Text("current zone".to_owned())),
                member("value", zone),
            ])
        }
        "set date setting" => {
            let _ = service.set_date_setting(words.first()?, words.get(1)?);
            applied()
        }
        "read current instant" => Json::Object(vec![
            member("kind", Json::Text("current instant".to_owned())),
            member(
                "value",
                Json::Text(service.read_current_instant(words.first()?)),
            ),
        ]),
        "data versions" => {
            let version = format!("tzdata{}", data::release());
            Json::Object(vec![
                member("data", Json::Text(version.clone())),
                member("rules", Json::Text(version)),
            ])
        }
        "define zone alias" => alias_outcome(service.names_mut().define_alias(&args)),
        "set abbreviation zone preference" => {
            set_outcome(service.names_mut().set_abbreviation_preference(&args))
        }
        "set offset zone preference" => {
            set_outcome(service.names_mut().set_offset_preference(&args))
        }
        "resolve first matching zone" => resolution(false, service.names().resolve_all(&args)),
        "resolve all matching zones" => resolution(true, service.names().resolve_all(&args)),
        _ => return None,
    })
}

fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut service = ZoneContext::new();
    let mut folder = Folder(None);
    let mut answers = Vec::with_capacity(actions.len());
    for a in actions {
        match action(&mut service, &mut folder, a) {
            Some(answer) => answers.push(answer),
            None => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(Json::List(answers))
}
