#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Scheme {
    Http,
    Https,
}

impl Scheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Scheme::Http => "http",
            Scheme::Https => "https",
        }
    }

    fn default_port(self) -> u16 {
        match self {
            Scheme::Http => 80,
            Scheme::Https => 443,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Target {
    pub scheme: Scheme,
    pub host: String,
    pub port: u16,
    pub path: String,
}

fn blank_or_control(s: &str) -> bool {
    s.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub fn parse(url: &str) -> Option<Target> {
    read_address(url).ok()
}

pub fn sayable(url: &str) -> String {
    match parse(url) {
        Some(t) => t.sayable(),
        None => format!("({} bytes)", url.trim().len()),
    }
}

pub fn place_key(url: &str) -> String {
    parse(url).map(|t| t.place_id()).unwrap_or_else(|| url.trim().to_string())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotAnAddress {
    Scheme,
    Port,
    Host,
    Shape,
}

pub fn read_address(url: &str) -> Result<Target, NotAnAddress> {
    let (scheme, rest) = url.trim().split_once("://").ok_or(NotAnAddress::Scheme)?;
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "http" => Scheme::Http,
        "https" => Scheme::Https,
        _ => return Err(NotAnAddress::Scheme),
    };
    let (authority, path) = match rest.find(['/', '?', '#']) {
        Some(i) if rest[i..].starts_with('/') => (&rest[..i], rest[i..].to_string()),
        Some(i) => (&rest[..i], format!("/{}", &rest[i..])),
        None => (rest, "/".to_string()),
    };
    if authority.contains('@') || blank_or_control(authority) || blank_or_control(&path) {
        return Err(NotAnAddress::Shape);
    }
    let port_of = |p: &str| p.parse::<u16>().map_err(|_| NotAnAddress::Port);
    let (host, port) = match authority.strip_prefix('[') {
        Some(inner) => {
            let (literal, after) = inner.split_once(']').ok_or(NotAnAddress::Host)?;
            literal.parse::<core::net::Ipv6Addr>().map_err(|_| NotAnAddress::Host)?;
            let port = match after {
                "" => scheme.default_port(),
                p => port_of(p.strip_prefix(':').ok_or(NotAnAddress::Host)?)?,
            };
            (&authority[..literal.len() + 2], port)
        }
        None => match authority.rsplit_once(':') {
            Some((h, p)) => (h, port_of(p)?),
            None => (authority, scheme.default_port()),
        },
    };
    if host.is_empty() {
        return Err(NotAnAddress::Host);
    }
    Ok(Target { scheme, host: host.to_ascii_lowercase(), port, path })
}

impl Target {
    pub fn authority(&self) -> String {
        if self.port == self.scheme.default_port() {
            self.host.clone()
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    pub fn sayable(&self) -> String {
        format!("{}://{}", self.scheme.as_str(), self.authority())
    }

    pub fn url(&self) -> String {
        format!("{}://{}{}", self.scheme.as_str(), self.authority(), self.path)
    }

    pub fn place_id(&self) -> String {
        let host = match self.dial_host().parse::<core::net::Ipv6Addr>() {
            Ok(v6) if self.host.starts_with('[') => format!("[{v6}]"),
            _ => self.host.clone(),
        };
        format!("{}://{}:{}{}", self.scheme.as_str(), host, self.port, self.path)
    }

    pub fn dial_host(&self) -> &str {
        self.host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(&self.host)
    }
}
