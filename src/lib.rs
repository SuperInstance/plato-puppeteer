//! Plato-Puppeteer: Desktop → MUD translation layer.
//! The outside world (desktop, browser, apps) becomes a text-based room
//! that an agent can navigate, examine, and act upon — like a MUD.

/// A MUD room representing a desktop state
#[derive(Debug, Clone)]
pub struct MudRoom {
    pub title: String,
    pub description: String,
    pub exits: Vec<Exit>,
    pub objects: Vec<MudObject>,
    pub npcs: Vec<MudNpc>,
}

/// An exit from a room (represents a navigable transition — tab, window, page)
#[derive(Debug, Clone)]
pub struct Exit {
    pub direction: String,    // e.g. "north", "tab:settings", "window:chrome"
    pub label: String,        // human-readable: "Settings Panel", "Chrome Browser"
    pub room_id: String,      // target room identifier
    pub exit_type: ExitType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExitType {
    Window,    // OS window switch
    Tab,       // browser tab
    Page,      // URL navigation
    Panel,     // settings/dialog panel
    Menu,      // menu navigation
    Back,      // go back
}

/// An object in the room (represents a UI element — button, field, image)
#[derive(Debug, Clone)]
pub struct MudObject {
    pub name: String,
    pub description: String,
    pub object_type: ObjectType,
    pub state: String,         // current state: "enabled", "disabled", "checked", "empty"
    pub interactable: bool,
    pub position: (usize, usize, usize, usize), // x, y, width, height
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObjectType {
    Button,
    TextField,
    Link,
    Image,
    Checkbox,
    Dropdown,
    Slider,
    Text,
    Icon,
    Container,
}

/// An NPC in the room (represents an active process, notification, or system agent)
#[derive(Debug, Clone)]
pub struct MudNpc {
    pub name: String,
    pub description: String,
    pub npc_type: NpcType,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NpcType {
    Notification,
    Process,
    SystemAgent,
    LoadingSpinner,
    Error,
}

/// An action the agent can take
#[derive(Debug, Clone)]
pub struct MudAction {
    pub verb: String,
    pub target: String,
    pub args: Vec<String>,
}

impl MudAction {
    pub fn click(target: &str) -> Self {
        Self { verb: "click".into(), target: target.into(), args: vec![] }
    }
    pub fn type_text(target: &str, text: &str) -> Self {
        Self { verb: "type".into(), target: target.into(), args: vec![text.into()] }
    }
    pub fn go(direction: &str) -> Self {
        Self { verb: "go".into(), target: direction.into(), args: vec![] }
    }
    pub fn examine(target: &str) -> Self {
        Self { verb: "examine".into(), target: target.into(), args: vec![] }
    }
    pub fn scroll(direction: &str, amount: usize) -> Self {
        Self { verb: "scroll".into(), target: direction.into(), args: vec![amount.to_string()] }
    }
    pub fn wait(secs: f64) -> Self {
        Self { verb: "wait".into(), target: "".into(), args: vec![secs.to_string()] }
    }
    pub fn screenshot() -> Self {
        Self { verb: "screenshot".into(), target: "".into(), args: vec![] }
    }
}

/// Render a MUD room as text for the agent
pub fn render_room(room: &MudRoom) -> String {
    let mut lines = Vec::new();

    // Title
    lines.push(format!("╔══ {} ══╗", room.title));
    lines.push(String::new());

    // Description
    for line in wrap_text(&room.description, 72) {
        lines.push(format!("  {}", line));
    }
    lines.push(String::new());

    // Exits
    if !room.exits.is_empty() {
        lines.push("  Exits:".to_string());
        for exit in &room.exits {
            lines.push(format!("    [{}] {} ({})", exit.direction, exit.label, exit.exit_type_label()));
        }
        lines.push(String::new());
    }

    // Objects
    if !room.objects.is_empty() {
        lines.push("  You see:".to_string());
        for obj in &room.objects {
            let interact = if obj.interactable { " interactable" } else { "" };
            lines.push(format!("    {} [{}] ({}) — {}{}", obj.name, obj.object_type_label(), obj.state, obj.description, interact));
        }
        lines.push(String::new());
    }

    // NPCs
    if !room.npcs.is_empty() {
        lines.push("  Present:".to_string());
        for npc in &room.npcs {
            lines.push(format!("    {} ({}): {} — {}", npc.name, npc.npc_type_label(), npc.status, npc.description));
        }
        lines.push(String::new());
    }

    lines.join("\n")
}

/// Parse an agent's text command into a MudAction
pub fn parse_command(input: &str) -> Result<MudAction, String> {
    let input = input.trim().to_lowercase();
    let parts: Vec<&str> = input.splitn(3, ' ').collect();

    match parts.get(0).map(|s| *s) {
        Some("go" | "walk" | "move" | "navigate") => {
            let dir = parts.get(1).ok_or("Go where?")?;
            Ok(MudAction::go(dir))
        }
        Some("click" | "press" | "tap" | "push") => {
            let target = parts.get(1).ok_or("Click what?")?;
            Ok(MudAction::click(target))
        }
        Some("type" | "enter" | "write" | "input") => {
            let target = parts.get(1).ok_or("Type into what?")?;
            let text = parts.get(2).unwrap_or(&"");
            Ok(MudAction::type_text(target, text))
        }
        Some("examine" | "look" | "inspect" | "read" | "check") => {
            let target = parts.get(1).copied().unwrap_or("room");
            Ok(MudAction::examine(target))
        }
        Some("scroll" | "page") => {
            let dir = parts.get(1).copied().unwrap_or("down");
            let amount: usize = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
            Ok(MudAction::scroll(dir, amount))
        }
        Some("wait" | "sleep" | "pause") => {
            let secs: f64 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
            Ok(MudAction::wait(secs))
        }
        Some("screenshot" | "capture" | "snap") => {
            Ok(MudAction::screenshot())
        }
        Some("help" | "?") => {
            Err("Commands: go <exit>, click <object>, type <field> <text>, examine <thing>, scroll <dir> <n>, wait <secs>, screenshot".into())
        }
        _ => Err(format!("Unknown command: '{}'. Type 'help' for commands.", input)),
    }
}

/// Translate a MudAction into a simulated external command
/// (In production, this would call actual desktop automation)
pub fn action_to_command(action: &MudAction) -> String {
    match action.verb.as_str() {
        "click" => format!("xdotool click --window {} 1", action.target),
        "type" => format!("xdotool type --delay 50 '{}'", action.args.first().unwrap_or(&"".into())),
        "go" => format!("navigate {}", action.target),
        "scroll" => format!("xdotool key {} Scroll_{}", 
            action.args.first().unwrap_or(&"3".into()),
            action.target),
        "wait" => format!("sleep {}", action.args.first().unwrap_or(&"1".into())),
        "screenshot" => "import -window root screenshot.png".into(),
        "examine" => format!("describe {}", action.target),
        _ => format!("echo unknown action: {}", action.verb),
    }
}

/// Build a MUD room from a desktop state description
pub fn room_from_desktop(title: &str, windows: &[DesktopWindow]) -> MudRoom {
    let mut exits = Vec::new();
    let mut objects = Vec::new();
    let mut npcs = Vec::new();

    for (i, win) in windows.iter().enumerate() {
        if i == 0 {
            // First window is the current room
            for (j, tab) in win.tabs.iter().enumerate() {
                if j == 0 {
                    // Current tab content → objects
                    for element in &tab.elements {
                        objects.push(element_to_object(element));
                    }
                    for notif in &tab.notifications {
                        npcs.push(MudNpc {
                            name: notif.title.clone(),
                            description: notif.body.clone(),
                            npc_type: NpcType::Notification,
                            status: "active".into(),
                        });
                    }
                } else {
                    exits.push(Exit {
                        direction: format!("tab:{}", j),
                        label: tab.title.clone(),
                        room_id: format!("window:{}:tab:{}", win.id, j),
                        exit_type: ExitType::Tab,
                    });
                }
            }
        } else {
            exits.push(Exit {
                direction: format!("window:{}", win.id),
                label: win.title.clone(),
                room_id: format!("window:{}", win.id),
                exit_type: ExitType::Window,
            });
        }
    }

    let description = format!("Desktop view. {} windows open. Current focus: {}.",
        windows.len(),
        windows.first().map(|w| w.title.as_str()).unwrap_or("none"));

    MudRoom { title: title.into(), description, exits, objects, npcs }
}

fn element_to_object(el: &UiElement) -> MudObject {
    MudObject {
        name: el.label.clone(),
        description: el.tooltip.clone().unwrap_or_default(),
        object_type: match el.element_type.as_str() {
            "button" => ObjectType::Button,
            "text" => ObjectType::TextField,
            "link" => ObjectType::Link,
            "image" => ObjectType::Image,
            "checkbox" => ObjectType::Checkbox,
            "dropdown" => ObjectType::Dropdown,
            "slider" => ObjectType::Slider,
            "heading" | "paragraph" => ObjectType::Text,
            "icon" => ObjectType::Icon,
            _ => ObjectType::Container,
        },
        state: el.state.clone(),
        interactable: el.interactable,
        position: el.position,
    }
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    text.split_whitespace()
        .fold(vec!["".to_string()], |mut lines, word| {
            let last = lines.last_mut().unwrap();
            if last.is_empty() {
                *last = word.into();
            } else if last.len() + 1 + word.len() <= width {
                *last = format!("{} {}", last, word);
            } else {
                lines.push(word.into());
            }
            lines
        })
}

// Stub types for desktop state — in production these would come from
// accessibility APIs, browser DevTools protocol, or screen scraping

#[derive(Debug, Clone)]
pub struct DesktopWindow {
    pub id: String,
    pub title: String,
    pub tabs: Vec<BrowserTab>,
}

#[derive(Debug, Clone)]
pub struct BrowserTab {
    pub title: String,
    pub url: String,
    pub elements: Vec<UiElement>,
    pub notifications: Vec<Notification>,
}

#[derive(Debug, Clone)]
pub struct UiElement {
    pub label: String,
    pub element_type: String,
    pub state: String,
    pub interactable: bool,
    pub position: (usize, usize, usize, usize),
    pub tooltip: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub title: String,
    pub body: String,
}

impl Exit {
    fn exit_type_label(&self) -> &'static str {
        match self.exit_type {
            ExitType::Window => "window",
            ExitType::Tab => "tab",
            ExitType::Page => "page",
            ExitType::Panel => "panel",
            ExitType::Menu => "menu",
            ExitType::Back => "back",
        }
    }
}

impl MudObject {
    fn object_type_label(&self) -> &'static str {
        match self.object_type {
            ObjectType::Button => "button",
            ObjectType::TextField => "field",
            ObjectType::Link => "link",
            ObjectType::Image => "image",
            ObjectType::Checkbox => "checkbox",
            ObjectType::Dropdown => "dropdown",
            ObjectType::Slider => "slider",
            ObjectType::Text => "text",
            ObjectType::Icon => "icon",
            ObjectType::Container => "container",
        }
    }
}

impl MudNpc {
    fn npc_type_label(&self) -> &'static str {
        match self.npc_type {
            NpcType::Notification => "notification",
            NpcType::Process => "process",
            NpcType::SystemAgent => "agent",
            NpcType::LoadingSpinner => "loading",
            NpcType::Error => "error",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_empty_room() {
        let room = MudRoom {
            title: "Desktop".into(),
            description: "An empty desktop.".into(),
            exits: vec![],
            objects: vec![],
            npcs: vec![],
        };
        let text = render_room(&room);
        assert!(text.contains("Desktop"));
        assert!(text.contains("An empty desktop"));
    }

    #[test]
    fn render_room_with_objects() {
        let room = MudRoom {
            title: "Chrome - GitHub".into(),
            description: "A browser window showing a GitHub repository.".into(),
            exits: vec![Exit {
                direction: "tab:2".into(),
                label: "Gmail".into(),
                room_id: "window:0:tab:2".into(),
                exit_type: ExitType::Tab,
            }],
            objects: vec![MudObject {
                name: "Star button".into(),
                description: "Star this repository".into(),
                object_type: ObjectType::Button,
                state: "enabled".into(),
                interactable: true,
                position: (100, 200, 80, 30),
            }],
            npcs: vec![],
        };
        let text = render_room(&room);
        assert!(text.contains("Star button"));
        assert!(text.contains("tab:2"));
        assert!(text.contains("Gmail"));
    }

    #[test]
    fn parse_go_command() {
        let action = parse_command("go tab:2").unwrap();
        assert_eq!(action.verb, "go");
        assert_eq!(action.target, "tab:2");
    }

    #[test]
    fn parse_click_command() {
        let action = parse_command("click submit button").unwrap();
        assert_eq!(action.verb, "click");
        assert_eq!(action.target, "submit");
    }

    #[test]
    fn parse_type_command() {
        let action = parse_command("type search hello world").unwrap();
        assert_eq!(action.verb, "type");
        assert_eq!(action.target, "search");
        assert_eq!(action.args, vec!["hello world"]);
    }

    #[test]
    fn parse_examine() {
        let action = parse_command("examine login form").unwrap();
        assert_eq!(action.verb, "examine");
    }

    #[test]
    fn parse_scroll() {
        let action = parse_command("scroll down 5").unwrap();
        assert_eq!(action.verb, "scroll");
        assert_eq!(action.target, "down");
        assert_eq!(action.args, vec!["5"]);
    }

    #[test]
    fn parse_help() {
        let result = parse_command("help");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Commands"));
    }

    #[test]
    fn parse_unknown() {
        let result = parse_command("fly moon");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown"));
    }

    #[test]
    fn action_to_command_click() {
        let action = MudAction::click("submit");
        let cmd = action_to_command(&action);
        assert!(cmd.contains("xdotool"));
    }

    #[test]
    fn room_from_desktop_builds() {
        let windows = vec![DesktopWindow {
            id: "0".into(),
            title: "Firefox".into(),
            tabs: vec![BrowserTab {
                title: "GitHub".into(),
                url: "https://github.com".into(),
                elements: vec![UiElement {
                    label: "Sign in".into(),
                    element_type: "button".into(),
                    state: "enabled".into(),
                    interactable: true,
                    position: (10, 20, 100, 40),
                    tooltip: Some("Sign in to GitHub".into()),
                }],
                notifications: vec![],
            }],
        }];
        let room = room_from_desktop("My Desktop", &windows);
        assert_eq!(room.title, "My Desktop");
        assert!(room.objects.iter().any(|o| o.name == "Sign in"));
    }

    #[test]
    fn npc_in_room() {
        let room = MudRoom {
            title: "VSCode".into(),
            description: "Code editor with a build running.".into(),
            exits: vec![],
            objects: vec![],
            npcs: vec![MudNpc {
                name: "Build Task".into(),
                description: "Compiling project...".into(),
                npc_type: NpcType::Process,
                status: "running".into(),
            }],
        };
        let text = render_room(&room);
        assert!(text.contains("Build Task"));
        assert!(text.contains("process"));
    }
}
