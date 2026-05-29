# plato-puppeteer — Desktop → MUD Translation Layer

The outside world (desktop, browser, apps) becomes a text-based room that an agent can navigate, examine, and act upon — like a MUD. Windows are rooms, UI elements are objects, notifications are NPCs.

**Part of the [Plato](https://github.com/SuperInstance/plato-shell) ecosystem.**

## What This Gives You

- **Desktop as MUD room** — title, description, exits (windows/tabs/pages), objects (UI elements)
- **UI element types** — Button, TextField, Link, Image, Checkbox, Dropdown, Slider, Text, Icon, Container
- **Exit types** — Window switch, browser tab, URL navigation, settings panel, menu, back
- **NPCs** — Notifications, active processes, system agents, loading spinners, errors
- **Agent actions** — click, type, scroll, submit, navigate, wait

## Quick Start

```rust
use plato_puppeteer::*;

// Desktop state becomes a MUD room
let room = MudRoom {
    title: "Chrome Browser — GitHub".into(),
    description: "A web browser showing a GitHub repository page.".into(),
    exits: vec![
        Exit { direction: "tab:2".into(), label: "Gmail".into(), room_id: "gmail-tab".into(), exit_type: ExitType::Tab },
    ],
    objects: vec![
        MudObject { name: "Search box".into(), object_type: ObjectType::TextField, state: "empty".into(), interactable: true, ..Default::default() },
    ],
    npcs: vec![
        MudNpc { name: "Notification: 3 unread".into(), npc_type: NpcType::Notification, status: "active".into(), ..Default::default() },
    ],
};

// Agent actions map to desktop operations
let action = MudAction { verb: "type".into(), target: "Search box".into(), parameter: Some("rust lang".into()) };
```

## How It Fits

The bridge between the real desktop world and the MUD-based agent world. Works with [plato-playwright](https://github.com/SuperInstance/plato-playwright) for browser automation and [plato-shell](https://github.com/SuperInstance/plato-shell) for the unified MUD environment. Used alongside [mud2scummvm](https://github.com/SuperInstance/mud2scummvm) for visual representation.

## Installation

```toml
[dependencies]
plato-puppeteer = "0.1"
```

## License

MIT
