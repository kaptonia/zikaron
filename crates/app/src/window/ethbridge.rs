use super::*;
use crate::ethbridge::Line;

pub(crate) fn flow_lines(ui: &mut egui::Ui, f: &mut card::Form, chain: u64, lines: &[Line], explorer: &str) -> Option<usize> {
    let mut press = None;
    for (i, l) in lines.iter().enumerate() {
        let lead = if l.warn { Mark::Warn } else { Mark::Busy };
        f.key(("chain-flow", chain, &l.id));
        let (_, hit) = f.line(ui, Some(card::Lead::Mark(lead)), &l.head, &l.sub, false, false, c(C::Ink), |ui| l.late && key::key(ui, explorer, Role::Secondary, true).clicked());
        if hit {
            press = Some(i);
        }
    }
    press
}
