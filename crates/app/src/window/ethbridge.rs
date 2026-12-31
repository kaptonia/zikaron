use super::*;
use crate::ethbridge::Line;

pub(crate) fn flow_lines(ui: &mut egui::Ui, f: &mut card::Form, chain: u64, lines: &[Line]) -> Option<(usize, usize)> {
    let mut press = None;
    for (i, l) in lines.iter().enumerate() {
        let lead = match l.mark {
            crate::ethbridge::LineMark::Busy => Mark::Busy,
            crate::ethbridge::LineMark::Ok => Mark::Ok,
            crate::ethbridge::LineMark::Warn => Mark::Warn,
        };
        f.key(("chain-flow", chain, &l.id));
        let (_, hit) = f.line(ui, Some(card::Lead::Mark(lead)), &l.head, &l.sub, false, false, c(C::Ink), |ui| {
            let mut hit = None;
            for (ki, k) in l.keys.iter().enumerate() {
                let role = if k.primary { Role::Commit } else { Role::Secondary };
                let resp = key::show(ui, key::Key::new(&k.word, role).enabled(k.why.is_none()));
                let clicked = match k.why.as_deref().filter(|w| !w.is_empty()) {
                    Some(w) => zikaron_ui::layer::tip(resp, w).clicked(),
                    None => resp.clicked(),
                };
                if clicked && k.why.is_none() {
                    hit = Some(ki);
                }
            }
            hit
        });
        if let Some(ki) = hit {
            press = Some((i, ki));
        }
    }
    press
}
