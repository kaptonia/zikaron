use super::*;

pub(super) fn pick_kit(
    shell: &mut Shell,
    from: &str,
    to: &str,
    ids: &str,
) -> Result<(usize, Vec<String>), crate::fault::Fault> {
    let home = shell.home.as_ref().ok_or_else(|| {
        crate::fault::Fault::known(crate::fault::Known::NoHome, String::new())
    })?;
    let pick = crate::kitx::Pick::parse_ids(from, to, ids)?;
    let got = crate::kitx::choose(home, &pick)?;
    Ok((got.items.len(), got.pulled))
}

pub(super) fn export_kit(
    shell: &mut Shell,
    from: &str,
    to: &str,
    ids: &str,
    attach: &str,
    note: &str,
    out: &str,
    form: &str,
    recipient: &str,
    recipient_key: &str,
    originals: &str,
    companion: bool,
    days: (&str, &str),
    leave_out: &[String],
) -> Result<Spawned, crate::fault::Fault> {
    let form = match form.trim() {
        "" => zikaron_glue::pack::Form::File,
        w => zikaron_glue::pack::Form::of(w).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::KitFormWord, w.to_string()))?,
    };
    let sealed_to = crate::addressedx::to_of(recipient, recipient_key)?;
    let word = crate::kitx::originals_word(originals).ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::KitOriginalsWord, originals.trim().to_string()))?;
    let main = crate::addressedx::main_of(&shell.settings, &shell.endpoints);
    let readonly = match sealed_to {
        Some(crate::addressedx::To::Address(_)) => shell.settings.watched(),
        _ => Vec::new(),
    };
    let root = shell
        .home
        .as_ref()
        .map(|h| h.root().to_path_buf())
        .ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
    let out = crate::home::landing(out)?.display().to_string();
    let mut pick = crate::kitx::Pick::parse_ids(from, to, ids)?;
    let (since, until) = (days.0.trim(), days.1.trim());
    if !since.is_empty() || !until.is_empty() {
        let home = shell.home.as_ref().ok_or_else(|| crate::fault::Fault::known(crate::fault::Known::NoHome, String::new()))?;
        let items = home.ledger()?.pile()?.items;
        let fragment = shell.audit.as_ref().map(|a| a.fragment.clone()).unwrap_or_else(crate::auditx::empty_fragment);
        let dated = crate::kitx::anchored_within(&items, &fragment, since, until)?;
        let chosen: Vec<String> = if pick.ids.is_empty() { dated } else { pick.ids.iter().filter(|x| dated.iter().any(|d| d.eq_ignore_ascii_case(x))).cloned().collect() };
        if chosen.is_empty() {
            return Err(crate::fault::Fault::known(crate::fault::Known::NothingInRange, format!("{since}..{until}")));
        }
        pick.ids = chosen;
    }
    let leave_out: Vec<String> = leave_out.iter().map(|x| x.trim().to_ascii_lowercase()).filter(|x| !x.is_empty()).collect();
    if !leave_out.is_empty() && !word.say_withdrawn {
        return Err(crate::fault::Fault::known(crate::fault::Known::KitOriginalsWord, originals.trim().to_string()));
    }
    let attachments: Vec<String> = attach
        .lines()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    let note = note.to_string();
    let publish = shell.settings.publish.clone();
    let ground = shell.settings.ground();
    let ask = crate::exitgate::ask_of(shell)?;
    Ok(shell.tasks.spawn(Kind::Kit, move || {
        let key = match sealed_to {
            None => None,
            Some(crate::addressedx::To::Key(k)) => Some(k),
            Some(crate::addressedx::To::Address(a)) => {
                crate::task::stage_at(Kind::Kit, 3);
                Some(crate::addressedx::key_for(&a, &main, &readonly)?)
            }
        };
        crate::task::stage_at(Kind::Kit, 0);
        let home = crate::home::Home::open(&root)?;
        let originals = crate::kitx::Originals::of(&crate::kitx::choose(&home, &pick)?);
        let (mut kept, mut left_out, mut unreadable) = (Vec::new(), Vec::new(), Vec::new());
        let (mut withdrawn, mut aside) = (Vec::new(), leave_out.clone());
        let mut attachments = attachments;
        let recorded = if word.say_withdrawn { crate::kitx::originals(&home, &pick)? } else { Vec::new() };
        if word.gather {
            let mut listed = Vec::new();
            let all = recorded.clone();
            if let Some(x) = leave_out.iter().find(|x| !all.iter().any(|o| o.id.eq_ignore_ascii_case(x))) {
                return Err(crate::fault::Fault::known(crate::fault::Known::NotInList, x.clone()));
            }
            for o in all.into_iter().filter(|o| !leave_out.iter().any(|x| o.id.eq_ignore_ascii_case(x))) {
                if !o.present {
                    unreadable.push((o.path.clone(), crate::fault::Fault::known(crate::fault::Known::FileMissing, o.path)));
                } else if !listed.contains(&o.path) && !attachments.contains(&o.path) {
                    listed.push(o.path);
                }
            }
            listed.append(&mut attachments);
            attachments = listed;
        }
        if word.say_withdrawn {
            withdrawn = crate::kitx::withdrawn_originals(&home, &pick)?.into_iter().map(|o| o.path).collect();
            aside.extend(crate::kitx::choose(&home, &pick)?.withdrawn);
        }
        crate::task::stage_at(Kind::Kit, 1);
        let total = attachments.len() as u64;
        for (i, p) in attachments.into_iter().enumerate() {
            crate::task::count(Kind::Kit, i as u64, total);
            match crate::kitx::digest_of(std::path::Path::new(p.trim())) {
                Ok(d) if originals.admits_any(&d) => kept.push(p),
                Ok(_) => left_out.push(p),
                Err(f) => unreadable.push((p, f)),
            }
        }
        crate::task::stage_at(Kind::Kit, 2);
        let pass = crate::exitgate::pass(&ask)?;
        let made = crate::kitx::export_to(
            &pass,
            &home,
            &pick,
            &kept,
            &note,
            std::path::Path::new(&out),
            form,
            key.as_ref(),
            companion,
        )?;
        if key.is_none() {
            if let Ok(pile) = crate::kitx::whole(&home) {
                crate::task::stage_at(Kind::Kit, 3);
                let _ = crate::sendx::proofs_beside(&pile, &ground, std::path::Path::new(&made.path));
            }
        }
        let bare = if word.say_withdrawn {
            let told = |p: &String| left_out.contains(p) || unreadable.iter().any(|(x, _)| x == p);
            let named: Vec<String> = recorded.into_iter().filter(|o| told(&o.path)).map(|o| o.id).collect();
            zikaron_glue::pack::without_original(&made.bare, &aside, &named)
        } else {
            Vec::new()
        };
        Ok(Done::Kit {
            root,
            publish,
            path: made.path,
            kit_id: made.kit_id,
            entries: made.entries,
            files: made.files,
            pulled: made.pulled,
            dropped: made.dropped,
            originals: made.originals,
            left_out,
            unreadable,
            withdrawn,
            bare,
            facts: made.facts,
            companion: made.companion,
        })
    }))
}
