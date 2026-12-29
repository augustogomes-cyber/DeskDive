//! Recognizes exact local commands and hands their updates to the control gate.
use url::Url;

use super::{Action, NormPoint, Target, Update};
use crate::desktop::MouseButton;
use crate::desktop::WindowInfo;

impl Update {
    pub(crate) fn instant_scroll(delta: i32) -> Self {
        Self::Ready(Action::Scroll {
            target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
            delta,
        })
    }
}

pub(super) fn parse(text: &str) -> Option<Update> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 80 {
        return None;
    }
    let lower = text.to_lowercase();
    if [" and ", " then ", "然后", "接着", "并且", ";", "，", ","]
        .iter()
        .any(|connector| lower.contains(connector))
    {
        return None;
    }
    if let Some(action) = show_targets_command(&lower) {
        return Some(action);
    }
    if lower.starts_with("open ")
        || lower.starts_with("abrir ")
        || lower.starts_with("abre ")
        || lower.starts_with("go to ")
        || lower.starts_with("goto ")
        || lower.starts_with("navigate to ")
    {
        let n = if lower.starts_with("open ") {
            "open ".len()
        } else if lower.starts_with("abrir ") {
            "abrir ".len()
        } else if lower.starts_with("abre ") {
            "abre ".len()
        } else if lower.starts_with("go to ") {
            "go to ".len()
        } else if lower.starts_with("goto ") {
            "goto ".len()
        } else {
            "navigate to ".len()
        };
        return open_target(text[n..].trim());
    }
    if lower.starts_with("type ")
        || lower.starts_with("digite ")
        || lower.starts_with("digitar ")
        || lower.starts_with("escreva ")
        || lower.starts_with("escrever ")
    {
        let n = if lower.starts_with("type ") {
            "type ".len()
        } else if lower.starts_with("digite ") {
            "digite ".len()
        } else if lower.starts_with("digitar ") {
            "digitar ".len()
        } else if lower.starts_with("escreva ") {
            "escreva ".len()
        } else {
            "escrever ".len()
        };
        return type_text(&text[n..]);
    }
    if lower.starts_with("press ")
        || lower.starts_with("pressione ")
        || lower.starts_with("aperte ")
        || lower.starts_with("tecle ")
        || lower.starts_with("tecla ")
    {
        let n = if lower.starts_with("press ") {
            "press ".len()
        } else if lower.starts_with("pressione ") {
            "pressione ".len()
        } else if lower.starts_with("aperte ") {
            "aperte ".len()
        } else if lower.starts_with("tecle ") {
            "tecle ".len()
        } else {
            "tecla ".len()
        };
        return press_chord(text[n..].trim());
    }
    // Named target / focus commands (explicit, conservative).
    if lower.starts_with("point to ")
        || lower.starts_with("apontar para ")
        || lower.starts_with("aponte para ")
        || lower.starts_with("look at ")
        || lower.starts_with("olhar para ")
        || lower.starts_with("veja ")
        || (lower.starts_with("inspect ") && !matches!(lower.as_str(), "inspect screen"))
        || lower.starts_with("inspecionar ")
        || lower.starts_with("highlight ")
        || lower.starts_with("destacar ")
        || lower.starts_with("destaque ")
        || lower.starts_with("focus window ")
        || lower.starts_with("focar janela ")
        || lower.starts_with("foque janela ")
        || lower.starts_with("focar em ")
        || lower.starts_with("click button ")
        || lower.starts_with("clique no botao ")
        || lower.starts_with("clique no bot?o ")
        || lower.starts_with("clicar no botao ")
        || lower.starts_with("clicar no bot?o ")
        || lower.starts_with("click on ")
        || lower.starts_with("clique em ")
        || lower.starts_with("clicar em ")
    {
        if lower.starts_with("click button ")
            || lower.starts_with("clique no botao ")
            || lower.starts_with("clique no bot?o ")
            || lower.starts_with("clicar no botao ")
            || lower.starts_with("clicar no bot?o ")
            || lower.starts_with("click on ")
            || lower.starts_with("clique em ")
            || lower.starts_with("clicar em ")
        {
            let prefix_len = if lower.starts_with("click button ") {
                "click button ".len()
            } else if lower.starts_with("clique no bot?o ") {
                "clique no bot?o ".len()
            } else if lower.starts_with("clique no botao ") {
                "clique no botao ".len()
            } else if lower.starts_with("clicar no bot?o ") {
                "clicar no bot?o ".len()
            } else if lower.starts_with("clicar no botao ") {
                "clicar no botao ".len()
            } else if lower.starts_with("click on ") {
                "click on ".len()
            } else if lower.starts_with("clique em ") {
                "clique em ".len()
            } else {
                "clicar em ".len()
            };
            let target = text[prefix_len..]
                .trim()
                .trim_end_matches(['.', '!', '?'])
                .trim();
            if let Some(target) = parse_target_ref(target) {
                return Some(Update::Ready(Action::Click {
                    target,
                    button: MouseButton::Left,
                    count: 1,
                }));
            }
            return None;
        }
        return named_target_command(text, &lower);
    }
    if lower.starts_with("click ")
        || lower.starts_with("double click ")
        || lower.starts_with("right click ")
        || lower.starts_with("middle click ")
        || lower.starts_with("clique ")
        || lower.starts_with("clicar ")
        || lower.starts_with("duplo clique ")
        || lower.starts_with("clique duplo ")
        || lower.starts_with("clique direito ")
        || lower.starts_with("botao direito ")
        || lower.starts_with("botão direito ")
        || lower.starts_with("clique do meio ")
    {
        return named_click_command(text, &lower);
    }

    let phrase = lower.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let phrase = phrase.trim_end_matches(['.', '!', '?']);
    let action = match phrase {
        "clear" | "clear screen" | "clear annotations" | "clear overlay" => Action::Clear,
        "stop" | "cancel" => Action::Stop,
        "click" | "left click" => Action::Click {
            target: point_target(),
            button: MouseButton::Left,
            count: 1,
        },
        "double click" | "double-click" => Action::Click {
            target: point_target(),
            button: MouseButton::Left,
            count: 2,
        },
        "right click" | "right-click" => Action::Click {
            target: point_target(),
            button: MouseButton::Right,
            count: 1,
        },
        "middle click" | "middle-click" => Action::Click {
            target: point_target(),
            button: MouseButton::Middle,
            count: 1,
        },
        "select all" => return Some(key_action(&["Ctrl", "a"])),
        "copy" | "copy selection" => return Some(key_action(&["Ctrl", "c"])),
        "paste" => return Some(key_action(&["Ctrl", "v"])),
        "cut" => return Some(key_action(&["Ctrl", "x"])),
        "undo" => return Some(key_action(&["Ctrl", "z"])),
        "redo" => return Some(key_action(&["Ctrl", "y"])),
        "new tab" => return Some(key_action(&["Ctrl", "t"])),
        "close tab" => return Some(key_action(&["Ctrl", "w"])),
        "address bar" | "focus address bar" => return Some(key_action(&["Ctrl", "l"])),
        "find on page" | "find in page" => return Some(key_action(&["Ctrl", "f"])),
        "zoom in" => return Some(key_action(&["Ctrl", "+"])),
        "zoom out" => return Some(key_action(&["Ctrl", "-"])),
        "reset zoom" | "actual size" => return Some(key_action(&["Ctrl", "0"])),
        "go back" => return Some(key_action(&["Alt", "Left"])),
        "go forward" => return Some(key_action(&["Alt", "Right"])),
        "switch apps" | "switch window" => return Some(key_action(&["Alt", "Tab"])),
        "show desktop" => return Some(key_action(&["Win", "D"])),
        "minimize window" => return Some(key_action(&["Win", "Down"])),
        "maximize window" => return Some(key_action(&["Win", "Up"])),
        "close window" => return Some(key_action(&["Alt", "F4"])),
        "look again" | "inspect" | "inspect screen" | "refresh view" => {
            Action::Inspect { target: None }
        }
        "enter" => return Some(key_action(&["Enter"])),
        "escape" | "esc" => return Some(key_action(&["Escape"])),
        "tab" => return Some(key_action(&["Tab"])),
        "press enter" => return Some(key_action(&["Enter"])),
        "press escape" => return Some(key_action(&["Escape"])),
        "press tab" => return Some(key_action(&["Tab"])),
        "reload page" | "refresh page" => return Some(key_action(&["Ctrl", "r"])),
        _ => {
            if let Some(secs) = wait_seconds(phrase) {
                return Some(Update::Ready(Action::Wait(
                    std::time::Duration::from_millis(secs),
                )));
            }
            if let Some(action) = open_app_or_folder(phrase) {
                return Some(action);
            }
            return Some(Update::instant_scroll(scroll_delta(phrase)?));
        }
    };
    Some(Update::Ready(action))
}

pub(super) fn parse_browser(text: &str, active_window: Option<&WindowInfo>) -> Option<Update> {
    if text.trim().chars().count() > 80 || !is_browser(active_window) {
        return None;
    }
    let phrase = text
        .to_ascii_lowercase()
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let (modifier, back, forward) = crate::desktop::BROWSER_SHORTCUTS;
    let keys: &[&str] = match phrase.trim_end_matches(['.', '!', '。', '！']) {
        "next tab" | "下一个标签页" => &["Ctrl", "Tab"],
        "previous tab" | "prev tab" | "上一个标签页" => &["Ctrl", "Shift", "Tab"],
        "select all" | "全选" => &[modifier, "a"],
        "reload" | "refresh" | "刷新" | "刷新页面" | "重新加载" => &[modifier, "r"],
        "back" | "go back" | "后退" | "返回上一页" => &back,
        "forward" | "go forward" | "前进" => &forward,
        "find" | "查找" | "页内查找" => &[modifier, "f"],
        _ => return None,
    };
    let chord = keys.iter().map(|key| (*key).to_owned()).collect();
    Some(Update::Ready(Action::Key { chord }))
}

fn point_target() -> Target {
    Target::Point(NormPoint { x: 0.5, y: 0.5 })
}

fn key_action(keys: &[&str]) -> Update {
    Update::Ready(Action::Key {
        chord: keys.iter().map(|k| (*k).to_string()).collect(),
    })
}

fn type_text(raw: &str) -> Option<Update> {
    // parse() passes the text after "type" (including the separating space).
    let text = raw.strip_prefix(' ').unwrap_or(raw);
    if text.is_empty()
        || text.chars().count() > 4000
        || text.contains('\n')
        || text.contains('\r')
        || text.contains('\0')
    {
        return None;
    }
    Some(Update::Ready(Action::Text(text.to_string())))
}

fn press_chord(raw: &str) -> Option<Update> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 80 {
        return None;
    }
    let parts: Vec<String> = raw
        .split('+')
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(normalize_key)
        .collect();
    if parts.is_empty() || parts.len() > 5 {
        return None;
    }
    if !parts.iter().all(|p| is_allowed_key(p)) {
        return None;
    }
    Some(Update::Ready(Action::Key { chord: parts }))
}

fn normalize_key(key: &str) -> String {
    let k = key
        .trim()
        .to_ascii_lowercase()
        .replace('_', " ")
        .replace('-', " ");
    match k.as_str() {
        "ctrl" | "control" | "ctl" => "Ctrl".into(),
        "alt" | "option" | "opt" => "Alt".into(),
        "shift" => "Shift".into(),
        "win" | "windows" | "super" | "meta" | "cmd" | "command" | "primary" => "Win".into(),
        "enter" | "return" => "Enter".into(),
        "esc" | "escape" => "Escape".into(),
        "tab" => "Tab".into(),
        "space" | "spacebar" => "Space".into(),
        "backspace" | "bksp" => "Backspace".into(),
        "delete" | "del" => "Delete".into(),
        "up" | "arrow up" | "up arrow" => "Up".into(),
        "down" | "arrow down" | "down arrow" => "Down".into(),
        "left" | "arrow left" | "left arrow" => "Left".into(),
        "right" | "arrow right" | "right arrow" => "Right".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pageup" | "page up" | "pgup" => "PageUp".into(),
        "pagedown" | "page down" | "pgdn" => "PageDown".into(),
        "plus" | "=" => "+".into(),
        "minus" => "-".into(),
        _ => {
            if k.len() == 1 {
                let c = k.chars().next().unwrap();
                if c.is_ascii_alphanumeric() {
                    return c.to_ascii_uppercase().to_string();
                }
            }
            if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
                if (1..=24).contains(&n) {
                    return format!("F{n}");
                }
            }
            key.trim().to_string()
        }
    }
}

fn is_allowed_key(key: &str) -> bool {
    matches!(
        key,
        "Ctrl"
            | "Alt"
            | "Shift"
            | "Win"
            | "Enter"
            | "Escape"
            | "Tab"
            | "Space"
            | "Backspace"
            | "Delete"
            | "Up"
            | "Down"
            | "Left"
            | "Right"
            | "Home"
            | "End"
            | "PageUp"
            | "PageDown"
            | "+"
            | "-"
    ) || (key.len() == 1 && key.chars().all(|c| c.is_ascii_alphanumeric()))
        || key
            .strip_prefix('F')
            .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)))
}

fn open_target(target: &str) -> Option<Update> {
    if let Some(u) = open_url(target) {
        return Some(u);
    }
    open_app_or_folder(
        target
            .trim()
            .trim_end_matches(['.', '!', '?'])
            .to_ascii_lowercase()
            .as_str(),
    )
}

fn named_target_command(text: &str, lower: &str) -> Option<Update> {
    let (verb, rest) = if lower.starts_with("point to ") {
        ("point", text["point to ".len()..].trim())
    } else if lower.starts_with("apontar para ") {
        ("point", text["apontar para ".len()..].trim())
    } else if lower.starts_with("aponte para ") {
        ("point", text["aponte para ".len()..].trim())
    } else if lower.starts_with("look at ") {
        ("point", text["look at ".len()..].trim())
    } else if lower.starts_with("olhar para ") {
        ("point", text["olhar para ".len()..].trim())
    } else if lower.starts_with("veja ") {
        ("point", text["veja ".len()..].trim())
    } else if lower.starts_with("inspect ") {
        ("point", text["inspect ".len()..].trim())
    } else if lower.starts_with("inspecionar ") {
        ("point", text["inspecionar ".len()..].trim())
    } else if lower.starts_with("highlight ")
        || lower.starts_with("destacar ")
        || lower.starts_with("destaque ")
    {
        let n = if lower.starts_with("highlight ") {
            "highlight ".len()
        } else if lower.starts_with("destacar ") {
            "destacar ".len()
        } else {
            "destaque ".len()
        };
        ("point", text[n..].trim())
    } else if lower.starts_with("focus window ") {
        ("focus", text["focus window ".len()..].trim())
    } else if lower.starts_with("focar janela ") {
        ("focus", text["focar janela ".len()..].trim())
    } else if lower.starts_with("foque janela ") {
        ("focus", text["foque janela ".len()..].trim())
    } else if lower.starts_with("focar em ") {
        ("focus", text["focar em ".len()..].trim())
    } else {
        return None;
    };
    let rest = rest.trim().trim_end_matches(['.', '!', '?']).trim();
    if rest.is_empty() || rest.chars().count() > 120 {
        return None;
    }
    let lower_rest = rest.to_ascii_lowercase();
    if [
        "how ",
        "what ",
        "why ",
        "when ",
        "where ",
        "who ",
        "can you",
        "could you",
        "please ",
    ]
    .iter()
    .any(|p| lower_rest.starts_with(p))
    {
        return None;
    }
    if verb == "focus" {
        return Some(Update::SemanticAction {
            intent: "focus_window".into(),
            target: rest.to_string(),
            expected_effect: "Focus window".into(),
        });
    }
    let target = parse_target_ref(rest)?;
    Some(Update::Ready(Action::Inspect {
        target: Some(target),
    }))
}

fn named_click_command(text: &str, lower: &str) -> Option<Update> {
    let (button, count, prefix_len) = if lower.starts_with("double click ")
        || lower.starts_with("duplo clique ")
        || lower.starts_with("clique duplo ")
    {
        let n = if lower.starts_with("double click ") {
            "double click ".len()
        } else if lower.starts_with("duplo clique ") {
            "duplo clique ".len()
        } else {
            "clique duplo ".len()
        };
        (MouseButton::Left, 2u8, n)
    } else if lower.starts_with("right click ")
        || lower.starts_with("clique direito ")
        || lower.starts_with("botao direito ")
        || lower.starts_with("bot?o direito ")
    {
        let n = if lower.starts_with("right click ") {
            "right click ".len()
        } else if lower.starts_with("clique direito ") {
            "clique direito ".len()
        } else if lower.starts_with("botao direito ") {
            "botao direito ".len()
        } else {
            "bot?o direito ".len()
        };
        (MouseButton::Right, 1u8, n)
    } else if lower.starts_with("middle click ") || lower.starts_with("clique do meio ") {
        let n = if lower.starts_with("middle click ") {
            "middle click ".len()
        } else {
            "clique do meio ".len()
        };
        (MouseButton::Middle, 1u8, n)
    } else if lower.starts_with("click ") {
        (MouseButton::Left, 1u8, "click ".len())
    } else if lower.starts_with("clique ") {
        (MouseButton::Left, 1u8, "clique ".len())
    } else if lower.starts_with("clicar ") {
        (MouseButton::Left, 1u8, "clicar ".len())
    } else {
        return None;
    };
    let target = text[prefix_len..]
        .trim()
        .trim_end_matches(['.', '!', '?'])
        .trim();
    if target.is_empty() || target.chars().count() > 120 {
        return None;
    }
    let lower_target = target.to_ascii_lowercase();
    if matches!(lower_target.as_str(), "here" | "this" | "there") {
        return Some(Update::Ready(Action::Click {
            target: point_target(),
            button,
            count,
        }));
    }
    let target = parse_target_ref(target)?;
    Some(Update::Ready(Action::Click {
        target,
        button,
        count,
    }))
}

fn open_app_or_folder(name: &str) -> Option<Update> {
    let target = match name {
        "downloads" | "downloads folder" | "my downloads" | "my downloads folder" => {
            "shell:Downloads"
        }
        "documents" | "documents folder" | "my documents" | "my documents folder" => {
            "shell:Documents"
        }
        "desktop" | "desktop folder" | "my desktop" | "my desktop folder" => "shell:Desktop",
        "pictures" | "pictures folder" | "my pictures" | "my pictures folder" => {
            "shell:My Pictures"
        }
        "videos" | "videos folder" | "my videos" | "my videos folder" => "shell:My Video",
        "music" | "music folder" | "my music" | "my music folder" => "shell:My Music",
        "home" | "home folder" => "shell:Profile",
        "recycle bin" | "trash" => "shell:RecycleBinFolder",
        "files" | "file explorer" | "explorer" => "explorer",
        "browser" | "the browser" | "web browser" | "default browser" => "https://www.google.com",
        "calculator" | "calc" => "calculator:",
        "notepad" => "notepad",
        "terminal" | "cmd" | "command prompt" => "cmd",
        "powershell" => "powershell",
        "settings" => "ms-settings:",
        _ => return None,
    };
    if target.starts_with("http://")
        || target.starts_with("https://")
        || target.ends_with(':')
        || target.starts_with("ms-")
        || target.starts_with("shell:")
    {
        return Some(Update::SemanticAction {
            intent: "open_url".into(),
            target: target.into(),
            expected_effect: "Open URL or shell location".into(),
        });
    }
    Some(Update::SemanticAction {
        intent: "launch_app".into(),
        target: target.into(),
        expected_effect: "Launch app or folder".into(),
    })
}

fn parse_target_ref(text: &str) -> Option<Target> {
    let raw = text.trim().trim_end_matches(['.', '!', '?']).trim();
    if raw.is_empty() || raw.chars().count() > 120 {
        return None;
    }
    let n = raw.strip_prefix('#').unwrap_or(raw);
    if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
        let id = n.parse::<u64>().ok()?;
        if id > 0 {
            return Some(Target::Node(id));
        }
    }
    Some(Target::Query(raw.to_string()))
}

fn show_targets_command(lower: &str) -> Option<Update> {
    let phrase = lower.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let phrase = phrase.trim_end_matches(['.', '!', '?']).trim();
    let show = matches!(
        phrase,
        "show targets"
            | "list targets"
            | "targets"
            | "show buttons"
            | "list buttons"
            | "mostrar alvos"
            | "listar alvos"
            | "mostre alvos"
            | "liste alvos"
            | "alvos"
            | "mostrar botoes"
            | "mostrar botões"
            | "listar botoes"
            | "listar botões"
            | "mostre botoes"
            | "mostre botões"
            | "liste botoes"
            | "liste botões"
    );
    show.then_some(Update::SemanticAction {
        intent: "list_targets".into(),
        target: String::new(),
        expected_effect: "Show target refs".into(),
    })
}

fn open_url(target: &str) -> Option<Update> {
    if target.starts_with('-') || target.contains(|c: char| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let url = Url::parse(target).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.has_host()).then(|| Update::SemanticAction {
        intent: "open_url".into(),
        target: target.into(),
        expected_effect: "Open URL".into(),
    })
}

fn scroll_delta(phrase: &str) -> Option<i32> {
    // The desktop backends use positive for up (X11 button 4) and negative
    // for down (X11 button 5).
    let small = [
        "a bit",
        "a little",
        "a little bit",
        "bit",
        "little",
        "slightly",
        "um pouco",
        "pouco",
        "um pouquinho",
    ];
    match phrase {
        "scroll up" | "??'??S??s" => Some(3),
        "scroll down" | "??'??<??s" => Some(-3),
        "page up" => Some(8),
        "page down" => Some(-8),
        "scroll up a bit"
        | "scroll up a little"
        | "scroll up a little bit"
        | "scroll up bit"
        | "scroll up little"
        | "scroll up slightly"
        | "rolar para cima um pouco"
        | "rolar pra cima um pouco"
        | "rolar para cima um pouquinho"
        | "rolar pra cima um pouquinho" => Some(1),
        "scroll down a bit"
        | "scroll down a little"
        | "scroll down a little bit"
        | "scroll down bit"
        | "scroll down little"
        | "scroll down slightly"
        | "rolar para baixo um pouco"
        | "rolar pra baixo um pouco"
        | "rolar para baixo um pouquinho"
        | "rolar pra baixo um pouquinho" => Some(-1),
        _ => {
            let (direction, count) = phrase.strip_prefix("scroll ")?.split_once(' ')?;
            let sign = match direction {
                "up" => 1,
                "down" => -1,
                _ => return None,
            };
            let count = count.trim();
            if small.contains(&count) {
                return Some(sign);
            }
            if !count.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let steps = count.bytes().fold(0, |steps, digit| {
                (steps * 10 + i32::from(digit - b'0')).min(20)
            });
            (steps > 0).then_some(sign * steps)
        }
    }
}

fn wait_seconds(phrase: &str) -> Option<u64> {
    let p = phrase.trim();
    let num = p.strip_prefix("wait ")?.trim();
    let num = num
        .strip_suffix(" seconds")
        .or_else(|| num.strip_suffix(" second"))
        .or_else(|| num.strip_suffix(" secs"))
        .or_else(|| num.strip_suffix(" sec"))
        .or_else(|| num.strip_suffix('s'))
        .unwrap_or(num)
        .trim();
    let n: f64 = num.parse().ok()?;
    if !(0.1..=30.0).contains(&n) {
        return None;
    }
    Some((n * 1000.0) as u64)
}

pub(super) fn is_browser(window: Option<&WindowInfo>) -> bool {
    const NAMES: &[&str] = &[
        "firefox", "chrome", "chromium", "brave", "safari", "vivaldi", "opera",
    ];
    const TITLE_EXACT: &[&str] = &[
        "firefox",
        "mozilla firefox",
        "google chrome",
        "chromium",
        "brave",
        "safari",
        "vivaldi",
        "opera",
        "microsoft edge",
    ];
    const TITLE_BROWSERS: &[&str] = &[
        "google chrome",
        "chrome",
        "chromium",
        "mozilla firefox",
        "firefox",
        "brave",
        "microsoft edge",
        "edge",
        "vivaldi",
        "opera",
        "safari",
    ];
    let Some(window) = window else { return false };
    let boundary = |c: char| !c.is_alphanumeric();
    let app = window
        .app
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    // Windows reports window classes here. Electron shares Chromium's classes.
    let generic = app.starts_with("chrome_widgetwin_")
        || matches!(
            app.as_str(),
            "chrome_renderwidgethosthwnd" | "mozillawindowclass"
        );
    if !app.is_empty() && !generic {
        // Hyphenated app IDs such as google-chrome and microsoft-edge split into tokens.
        return app
            .split(boundary)
            .any(|token| NAMES.contains(&token) || matches!(token, "msedge" | "edge" | "arc"));
    }
    let title = window.title.trim().to_ascii_lowercase();
    TITLE_EXACT.contains(&title.as_str())
        || TITLE_BROWSERS.iter().any(|browser| {
            title.ends_with(&format!(" - {browser}"))
                || title.ends_with(&format!(" — {browser}"))
                || title.ends_with(&format!(" | {browser}"))
                || title.ends_with(&format!(" ({browser})"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_clear_and_scroll_phrases_follow_the_desktop_scroll_sign() {
        for text in [
            "clear",
            "  CLEAR\t SCREEN!  ",
            "clear annotations.",
            "clear overlay",
        ] {
            assert_eq!(parse(text), Some(Update::Ready(Action::Clear)), "{text}");
        }
        for (text, delta) in [
            ("scroll up", 3),
            ("scroll up a bit", 1),
            ("scroll up a little", 1),
            ("scroll up slightly", 1),
            ("scroll up 5", 5),
            ("scroll up 100000000000000000000", 20),
            ("page up", 8),
            ("rolar para cima um pouco", 1),
            ("scroll down", -3),
            ("scroll down a little", -1),
            ("scroll down a bit", -1),
            ("scroll down slightly", -1),
            ("scroll down 25", -20),
            ("page down", -8),
            ("rolar para baixo um pouco", -1),
        ] {
            assert_eq!(
                parse(text),
                Some(Update::Ready(Action::Scroll {
                    target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
                    delta,
                })),
                "{text}"
            );
        }
    }

    #[test]
    fn rejects_composite_and_unrecognized_commands() {
        for text in [
            "",
            "   ",
            "clear screen AND scroll up",
            "clear THEN next tab",
            "clear;scroll down",
            "clear,scroll down",
            "scroll down 0",
            "scroll up -5",
            "scroll down 3 pages",
            "type",
            "type ",
            "press",
            "press ",
            "press rm -rf /",
            "again",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
        let long = format!("open https://example.com/{}", "界".repeat(60));
        assert_eq!(parse(&long), None);
    }

    #[test]
    fn tab_switching_requires_a_browser_name_or_token() {
        let window = |app: &str, title: &str| WindowInfo {
            editable: None,
            id: String::new(),
            title: title.into(),
            app: Some(app.into()),
            bounds: None,
        };
        let firefox = window("FireFox", "Inbox");
        let chrome = window("org.chromium.Chromium", "Draft");
        let safari = window("", "Inbox (Safari)");
        let editor = window("Editor", "Knowledge");
        let next = Some(Update::Ready(Action::Key {
            chord: vec!["Ctrl".into(), "Tab".into()],
        }));
        let previous = Some(Update::Ready(Action::Key {
            chord: vec!["Ctrl".into(), "Shift".into(), "Tab".into()],
        }));

        assert_eq!(parse_browser("next tab", Some(&firefox)), next);
        assert_eq!(parse_browser("previous tab", Some(&chrome)), previous);
        for text in ["previous tab", "prev tab"] {
            assert_eq!(parse_browser(text, Some(&safari)), previous);
        }
        assert_eq!(parse_browser("next tab", Some(&editor)), None);
        assert_eq!(parse_browser("next tab", None), None);
        assert_eq!(parse("next tab"), None);
        assert_eq!(
            parse_browser("NEXT TAB!", Some(&window("", "Inbox - Microsoft Edge"))),
            next
        );
    }

    #[test]
    fn local_commands_cover_wait_and_inspect() {
        assert_eq!(
            parse("page up"),
            Some(Update::Ready(Action::Scroll {
                target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
                delta: 8,
            }))
        );
        assert_eq!(
            parse("page down"),
            Some(Update::Ready(Action::Scroll {
                target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
                delta: -8,
            }))
        );
        assert_eq!(
            parse("refresh page"),
            Some(Update::Ready(Action::Key {
                chord: vec!["Ctrl".into(), "r".into()]
            }))
        );
        assert_eq!(
            parse("wait 2 seconds"),
            Some(Update::Ready(Action::Wait(
                std::time::Duration::from_millis(2000)
            )))
        );
        assert_eq!(
            parse("wait 0.5s"),
            Some(Update::Ready(Action::Wait(
                std::time::Duration::from_millis(500)
            )))
        );
        assert_eq!(
            parse("look again"),
            Some(Update::Ready(Action::Inspect { target: None }))
        );
        assert_eq!(
            parse("point to Save"),
            Some(Update::Ready(Action::Inspect {
                target: Some(Target::Query("Save".into()))
            }))
        );
        assert_eq!(
            parse("show targets"),
            Some(Update::SemanticAction {
                intent: "list_targets".into(),
                target: String::new(),
                expected_effect: "Show target refs".into(),
            })
        );
        assert_eq!(
            parse("mostrar alvos"),
            Some(Update::SemanticAction {
                intent: "list_targets".into(),
                target: String::new(),
                expected_effect: "Show target refs".into(),
            })
        );
        assert_eq!(
            parse("highlight 12"),
            Some(Update::Ready(Action::Inspect {
                target: Some(Target::Node(12))
            }))
        );
        assert_eq!(
            parse("click #7"),
            Some(Update::Ready(Action::Click {
                target: Target::Node(7),
                button: MouseButton::Left,
                count: 1
            }))
        );
        assert_eq!(
            parse("click Submit"),
            Some(Update::Ready(Action::Click {
                target: Target::Query("Submit".into()),
                button: MouseButton::Left,
                count: 1
            }))
        );
        assert_eq!(
            parse("focus window Notepad"),
            Some(Update::SemanticAction {
                intent: "focus_window".into(),
                target: "Notepad".into(),
                expected_effect: "Focus window".into()
            })
        );
        assert_eq!(
            parse("press enter"),
            Some(Update::Ready(Action::Key {
                chord: vec!["Enter".into()]
            }))
        );
        assert_eq!(
            parse("switch window"),
            Some(Update::Ready(Action::Key {
                chord: vec!["Alt".into(), "Tab".into()]
            }))
        );
    }

    #[test]
    fn local_commands_cover_click_type_press_and_open_folder() {
        assert_eq!(
            parse("click"),
            Some(Update::Ready(Action::Click {
                target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
                button: MouseButton::Left,
                count: 1,
            }))
        );
        assert_eq!(
            parse("double click"),
            Some(Update::Ready(Action::Click {
                target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
                button: MouseButton::Left,
                count: 2,
            }))
        );
        assert_eq!(
            parse("right click"),
            Some(Update::Ready(Action::Click {
                target: Target::Point(NormPoint { x: 0.5, y: 0.5 }),
                button: MouseButton::Right,
                count: 1,
            }))
        );
        assert_eq!(
            parse("type hello world"),
            Some(Update::Ready(Action::Text("hello world".into())))
        );
        assert_eq!(
            parse("press ctrl+l"),
            Some(Update::Ready(Action::Key {
                chord: vec!["Ctrl".into(), "L".into()]
            }))
        );
        assert_eq!(
            parse("press Enter"),
            Some(Update::Ready(Action::Key {
                chord: vec!["Enter".into()]
            }))
        );
        assert_eq!(
            parse("open downloads"),
            Some(Update::SemanticAction {
                intent: "open_url".into(),
                target: "shell:Downloads".into(),
                expected_effect: "Open URL or shell location".into(),
            })
        );
        assert_eq!(parse("scroll down"), Some(Update::instant_scroll(-3)));
        assert_eq!(parse("scroll up 5"), Some(Update::instant_scroll(5)));
    }

    #[test]
    fn opens_only_a_single_http_url_and_preserves_its_spelling() {
        for target in ["https://example.com/Mixed?q=2", "http://localhost:8080"] {
            assert_eq!(
                parse(&format!("  OpEn  {target}  ")),
                Some(Update::SemanticAction {
                    intent: "open_url".into(),
                    target: target.into(),
                    expected_effect: "Open URL".into(),
                })
            );
        }
        for text in [
            "open ",
            "open https://",
            "open -https://example.com",
            "open ftp://example.com/",
            "open file:///tmp/example",
            "open https://example.com/ next please",
            "open https://exam\tple.com",
            "open https://example.com/\0abc",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn browser_shortcuts_are_exact_and_require_browser_focus() {
        let mut window = WindowInfo {
            editable: None,
            id: String::new(),
            title: "Inbox".into(),
            app: Some("Firefox".into()),
            bounds: None,
        };
        for text in ["select all and press delete", "find foo"] {
            assert_eq!(parse_browser(text, Some(&window)), None, "{text}");
        }
        for (text, chord) in [
            ("select all", vec!["Ctrl", "a"]),
            ("next tab", vec!["Ctrl", "Tab"]),
            ("previous tab", vec!["Ctrl", "Shift", "Tab"]),
            ("go back", vec!["Alt", "Left"]),
            ("go forward", vec!["Alt", "Right"]),
        ] {
            let got = parse_browser(text, Some(&window)).unwrap();
            match got {
                Update::Ready(Action::Key { chord: got }) => {
                    assert_eq!(
                        got,
                        chord.into_iter().map(|s| s.to_string()).collect::<Vec<_>>()
                    );
                }
                _ => panic!("expected key action for {text}"),
            }
        }
        window.app = Some("Code.exe".into());
        window.title = "main.rs - Visual Studio Code".into();
        assert_eq!(parse_browser("next tab", Some(&window)), None);
    }
}
