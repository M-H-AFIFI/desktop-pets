//! The tray icon on Linux, as a StatusNotifierItem: the kind KDE, Xfce,
//! Cinnamon, MATE and GNOME (with the AppIndicator extension) all show.
//! It runs on its own thread; menu picks come back through a channel.

use std::sync::mpsc::{channel, Receiver, Sender};

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem, SubMenu};
use ksni::{Icon, MenuItem, ToolTip};

use super::{Cmd, Item};

pub const ICON_SIZE: usize = 32;

/// A menu line with its pick reduced to plain data, so the tray thread
/// owns everything it shows.
#[derive(Clone)]
enum Line {
    Action(String, Option<Cmd>),
    Check(String, bool, Cmd),
    Sub(String, Vec<Line>),
    Sep,
}

fn lines(items: &[Item]) -> Vec<Line> {
    items
        .iter()
        .map(|i| match i {
            Item::Action(l, c) => Line::Action(l.clone(), *c),
            Item::Check(l, on, c) => Line::Check(l.clone(), *on, *c),
            Item::Sub(l, sub) => Line::Sub(l.clone(), lines(sub)),
            Item::Sep => Line::Sep,
        })
        .collect()
}

/// Underscores mark keyboard shortcuts in these menus; double them so a
/// name shows as written.
fn plain(label: &str) -> String {
    label.replace('_', "__")
}

struct PetTray {
    icon: Icon,
    tip: String,
    menu: Vec<Line>,
    tx: Sender<Cmd>,
}

fn build(lines: &[Line]) -> Vec<MenuItem<PetTray>> {
    lines
        .iter()
        .map(|l| match l {
            Line::Sep => MenuItem::Separator,
            Line::Action(label, cmd) => {
                let cmd = *cmd;
                StandardItem {
                    label: plain(label),
                    enabled: cmd.is_some(),
                    activate: Box::new(move |t: &mut PetTray| {
                        if let Some(c) = cmd {
                            let _ = t.tx.send(c);
                        }
                    }),
                    ..Default::default()
                }
                .into()
            }
            Line::Check(label, on, cmd) => {
                let cmd = *cmd;
                CheckmarkItem {
                    label: plain(label),
                    checked: *on,
                    activate: Box::new(move |t: &mut PetTray| {
                        let _ = t.tx.send(cmd);
                    }),
                    ..Default::default()
                }
                .into()
            }
            Line::Sub(label, sub) => SubMenu { label: plain(label), submenu: build(sub), ..Default::default() }.into(),
        })
        .collect()
}

impl ksni::Tray for PetTray {
    fn id(&self) -> String {
        "desktop-pets".into()
    }

    fn title(&self) -> String {
        "Taskbar Companions".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![Icon { width: self.icon.width, height: self.icon.height, data: self.icon.data.clone() }]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: self.tip.clone(), ..Default::default() }
    }

    /// A click on the icon calls the pets over.
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(Cmd::Call);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        build(&self.menu)
    }

    fn watcher_offline(&self, _reason: ksni::OfflineReason) -> bool {
        // keep waiting: the panel may come back after a restart
        true
    }
}

pub struct Tray {
    handle: Option<Handle<PetTray>>,
    rx: Receiver<Cmd>,
}

fn icon_bytes(px: &[u32]) -> Vec<u8> {
    // ARGB in network byte order
    px.iter().flat_map(|p| p.to_be_bytes()).collect()
}

impl Tray {
    pub fn new() -> Tray {
        let (tx, rx) = channel();
        let tray = PetTray {
            icon: Icon { width: ICON_SIZE as i32, height: ICON_SIZE as i32, data: vec![0; ICON_SIZE * ICON_SIZE * 4] },
            tip: "Taskbar Companions".into(),
            menu: Vec::new(),
            tx,
        };
        let handle = tray.assume_sni_available(true).spawn().ok();
        Tray { handle, rx }
    }

    pub fn works(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_closed())
    }

    pub fn set_icon(&mut self, px: &[u32], tip: &str) {
        let Some(h) = &self.handle else { return };
        let data = icon_bytes(px);
        let tip = tip.to_string();
        h.update(move |t| {
            t.icon.data = data;
            t.tip = tip;
        });
    }

    pub fn set_menu(&mut self, items: &[Item]) {
        let Some(h) = &self.handle else { return };
        let menu = lines(items);
        h.update(move |t| t.menu = menu);
    }

    pub fn picks(&mut self) -> Vec<Cmd> {
        self.rx.try_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_bytes_are_argb_in_network_order() {
        assert_eq!(icon_bytes(&[0x11223344]), vec![0x11, 0x22, 0x33, 0x44]);
    }

    #[test]
    fn underscores_show_as_written() {
        assert_eq!(plain("a_b"), "a__b");
    }
}
