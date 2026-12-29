//! The pets that sit down to work with your coding tools.

use super::habits::note;
use crate::activity::Tool;
use crate::hooks;
use crate::raster::mix;
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{Facts, Hit, State, CW, X};

pub fn draw(ui: &mut Ui, f: &Facts, s: &State, top: f32) -> f32 {
    let pal = ui.pal;
    let row = 92.0;
    let n = Tool::ALL.len();
    ui.card(X, top, CW, row * n as f32);
    for (j, tool) in Tool::ALL.into_iter().enumerate() {
        let y = top + row * j as f32;
        if !ui.visible(y, row) {
            continue;
        }
        if j > 0 {
            ui.divider(X + 20.0, y, CW - 40.0);
        }
        // the buddy at its laptop, or an empty desk
        let stage = (X + 14.0, y + 12.0, 92.0, 68.0);
        let buddy = f.find(f.cfg.tool_pet(tool));
        match buddy {
            Some(i) => {
                let sheet = &f.sheets[i];
                let colour = mix(pal.surface, body_colour(sheet), 0.28);
                let anim = sheet.anim(crate::draw::pick(sheet, "work"));
                ui.stage(frame(anim, s.t + j as f32 * 0.5), &sheet.palette, stage, colour, 3.0, 0.0);
            }
            None => {
                let empty = mix(pal.surface, pal.text, 0.05);
                ui.fill(stage.0, stage.1, stage.2, stage.3, 12.0, empty);
                ui.icon_at(
                    "laptop",
                    stage.0 + 46.0,
                    stage.1 + 36.0,
                    3.0,
                    [mix(empty, pal.text, 0.3), mix(empty, pal.text, 0.15), empty],
                    false,
                );
            }
        }
        let tx = X + 124.0;
        let bx = X + CW - 20.0 - 172.0;
        ui.left(tx, y + 23.0, bx - tx - 12.0, 24.0, tool.label(), Font::Name, pal.text);
        ui.left(tx, y + 47.0, bx - tx - 12.0, 20.0, hooks::setup_hint(tool), Font::Small, pal.subtext);

        let name = buddy.map_or("Nobody", |i| f.sheets[i].name.as_str());
        ui.round_button(bx + 13.0, y + 28.0, 13.0, "back", false, Hit::ToolPet(tool, -1));
        ui.centre(bx + 26.0, y + 13.0, 120.0, 30.0, name, Font::Strong, pal.text);
        ui.round_button(bx + 159.0, y + 28.0, 13.0, "back", true, Hit::ToolPet(tool, 1));
        let done = s.copied.is_some_and(|(t, _)| t == tool);
        ui.button(
            bx,
            y + 48.0,
            172.0,
            if done { "check" } else { "" },
            if done { "Copied" } else { "Copy the setup" },
            Hit::CopyHooks(tool),
            false,
        );
    }
    let y = top + row * n as f32 + 16.0;
    let text = "Copy the setup, paste it into the file named under the tool, and restart the tool. That's it: from then on the pet \
                types when it types, taps its foot when it's waiting for you, and throws a little party at the end.";
    let y = note(ui, y, "pencil", text) + 10.0;
    let text = "On a local model through Unsloth? Open Claude Code, OpenCode or Hermes with unsloth start and the same setup works.";
    note(ui, y, "cup", text)
}
