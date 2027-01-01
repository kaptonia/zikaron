pub struct Import {
    pub module: String,
    pub name: String,
}

struct At<'a>(&'a [u8]);

impl<'a> At<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (one, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(one)
    }

    fn number(&mut self) -> Option<usize> {
        let mut out = 0usize;
        for shift in (0..35).step_by(7) {
            let b = self.take(1)?[0];
            out |= usize::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Some(out);
            }
        }
        None
    }

    fn text(&mut self) -> Option<String> {
        let n = self.number()?;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }

    fn limits(&mut self) -> Option<()> {
        let bounded = self.take(1)?[0] & 1 == 1;
        self.number()?;
        if bounded {
            self.number()?;
        }
        Some(())
    }
}

fn section(module: &[u8], wanted: u8) -> Option<At<'_>> {
    let mut at = At(module.strip_prefix(b"\0asm\x01\0\0\0")?);
    let mut found = At(&[]);
    while !at.0.is_empty() {
        let kind = at.take(1)?[0];
        let size = at.number()?;
        let body = At(at.take(size)?);
        if kind == wanted && found.0.is_empty() {
            found = body;
        }
    }
    Some(found)
}

pub fn imports(module: &[u8]) -> Option<Vec<Import>> {
    let mut body = section(module, 2)?;
    let mut out = Vec::new();
    if body.0.is_empty() {
        return Some(out);
    }
    for _ in 0..body.number()? {
        out.push(Import { module: body.text()?, name: body.text()? });
        match body.take(1)?[0] {
            0 => {
                body.number()?;
            }
            1 => {
                body.take(1)?;
                body.limits()?;
            }
            2 => body.limits()?,
            3 => {
                body.take(2)?;
            }
            _ => return None,
        }
    }
    Some(out)
}

pub fn exported_calls(module: &[u8]) -> Option<Vec<String>> {
    let mut body = section(module, 7)?;
    let mut out = Vec::new();
    if body.0.is_empty() {
        return Some(out);
    }
    for _ in 0..body.number()? {
        let name = body.text()?;
        let kind = body.take(1)?[0];
        body.number()?;
        if kind == 0 {
            out.push(name);
        }
    }
    Some(out)
}
