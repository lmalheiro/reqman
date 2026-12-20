//! Who may use an editor that several people share, and what each may do.
//!
//! The user of this machine gives each of them a name and a role, with the
//! command `reqman-editor users`, and reqman draws the password. A file of
//! that user, outside any repository, keeps the list. It is read at each
//! request, so that a change of it counts from the next one.
//!
//! A password is 20 letters that a machine drew, and not a word that somebody
//! chose: nobody guesses one of them, however often they try. So no number of
//! wrong ones locks anybody out, and a plain digest keeps them.

// IMP-EDITOR.ACCESS-01: satisfy FDS-TENANT.ENTRY-01 steps 1 to 5: the list of users, the passwords, the sessions and the roles; the server asks them at each request

use hyper::Uri;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

/// What a role lets its users do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Read,
    Write,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Reads the specification
    Reader,
    /// Reads the specification, and edits it
    Author,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Reader, Role::Author];

    pub fn name(self) -> &'static str {
        match self {
            Role::Reader => "reader",
            Role::Author => "author",
        }
    }

    pub fn may(self, permission: Permission) -> bool {
        match (self, permission) {
            (_, Permission::Read) | (Role::Author, Permission::Write) => true,
            (Role::Reader, Permission::Write) => false,
        }
    }
}

/// Somebody who may sign in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct User {
    pub name: String,
    pub role: Role,
    /// The main file of the specification that they may open.
    specification: PathBuf,
    /// The digest of their password.
    password: String,
}

/// The file, with the users of every specification of this machine's user.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    #[serde(default, rename = "user")]
    users: Vec<User>,
}

/// The users of one specification.
pub struct Users {
    file: PathBuf,
    specification: PathBuf,
}

impl Users {
    /// Those who may open the specification with this main file, as the user
    /// of this machine lists them.
    pub fn of(specification: PathBuf) -> Result<Users, String> {
        let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let home = |rest| var("HOME").map(|h| h.join(rest));
        let data = if cfg!(windows) {
            var("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            home("Library/Application Support")
        } else {
            var("XDG_DATA_HOME").or_else(|| home(".local/share"))
        };
        let data = data.ok_or("this system names no directory for the data of its user")?;
        Ok(Users::at(data.join("reqman").join("users.toml"), specification))
    }

    /// Those that another file lists.
    pub fn at(file: PathBuf, specification: PathBuf) -> Users {
        Users { file, specification }
    }

    /// Where the list is kept.
    pub fn file(&self) -> &Path {
        &self.file
    }

    fn read(&self) -> Result<List, String> {
        match std::fs::read_to_string(&self.file) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {}", self.file.display(), e.message())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(List::default()),
            Err(e) => Err(format!("{}: {e}", self.file.display())),
        }
    }

    pub fn list(&self) -> Result<Vec<User>, String> {
        Ok(self.read()?.users.into_iter().filter(|u| u.specification == self.specification).collect())
    }

    fn find(&self, name: &str) -> Result<Option<User>, String> {
        Ok(self.list()?.into_iter().find(|u| u.name == name))
    }

    /// Adds somebody, and returns their password, which nothing can tell
    /// later.
    pub fn add(&self, name: &str, role: Role) -> Result<String, String> {
        let name = named(name)?;
        self.change(|users| {
            if users.iter().any(|u| u.name == name && u.specification == self.specification) {
                return Err(format!("{name} is a user already"));
            }
            let password = draw()?;
            let digest = digest(&password);
            users.push(User { name, role, specification: self.specification.clone(), password: digest });
            Ok(password)
        })
    }

    pub fn set_role(&self, name: &str, role: Role) -> Result<(), String> {
        self.change(|users| {
            self.one(users, name)?.role = role;
            Ok(())
        })
    }

    /// Gives somebody another password. It ends their sessions.
    pub fn renew(&self, name: &str) -> Result<String, String> {
        self.change(|users| {
            let password = draw()?;
            self.one(users, name)?.password = digest(&password);
            Ok(password)
        })
    }

    pub fn remove(&self, name: &str) -> Result<(), String> {
        self.change(|users| {
            let gone = self.one(users, name)?.clone();
            users.retain(|u| *u != gone);
            Ok(())
        })
    }

    fn one<'a>(&self, users: &'a mut [User], name: &str) -> Result<&'a mut User, String> {
        let name = named(name)?;
        let held = users.iter_mut().find(|u| u.name == name && u.specification == self.specification);
        held.ok_or_else(|| format!("{name} is no user of {}", self.specification.display()))
    }

    /// Changes the list. Its file is written whole or not at all, and only
    /// its user can read it.
    fn change<T>(&self, change: impl FnOnce(&mut Vec<User>) -> Result<T, String>) -> Result<T, String> {
        const HEAD: &str =
            "# Who may sign in to the editors that this user shares: see `reqman-editor users --help`.\n";
        let mut list = self.read()?;
        let out = change(&mut list.users)?;
        let text = toml::to_string(&list).map_err(|e| e.to_string())?;
        let dir = self.file.parent().unwrap_or(Path::new("."));
        let write = || -> std::io::Result<()> {
            let mut made = std::fs::DirBuilder::new();
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut made, 0o700);
            made.recursive(true).create(dir)?;
            // Such a file is its user's alone.
            let mut beside = tempfile::NamedTempFile::new_in(dir)?;
            write!(beside, "{HEAD}\n{text}")?;
            beside.as_file().sync_all()?;
            beside.persist(&self.file)?;
            Ok(())
        };
        write().map_err(|e| format!("{}: {e}", self.file.display()))?;
        Ok(out)
    }
}

/// A name as the list has it. A phone begins one with a capital.
pub fn named(text: &str) -> Result<String, String> {
    let name = text.trim().to_lowercase();
    let fits = |c: char| c.is_ascii_alphanumeric() || "._-@+".contains(c);
    if name.is_empty() || name.len() > 64 || !name.chars().all(fits) {
        return Err(format!("“{text}” is no name for a user: take up to 64 of the characters a–z, 0–9 and . _ - @ +"));
    }
    Ok(name)
}

/// A password: 100 bits, in letters and digits that nobody takes for each
/// other.
fn draw() -> Result<String, String> {
    const LETTERS: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";
    let mut bytes = [0u8; 20];
    getrandom::fill(&mut bytes).map_err(|e| format!("no random numbers: {e}"))?;
    let letters = bytes.map(|b| char::from(LETTERS[usize::from(b) % LETTERS.len()]));
    Ok(letters.chunks(5).map(String::from_iter).collect::<Vec<_>>().join("-"))
}

/// Names a password, whatever its letter case, its hyphens and its spaces, and
/// with the letters that a reader may take for digits as these.
fn digest(password: &str) -> String {
    let letters = password.chars().filter(|c| !c.is_whitespace() && *c != '-').map(|c| match c.to_ascii_lowercase() {
        'o' => '0',
        'i' | 'l' => '1',
        c => c,
    });
    format!("sha256:{}", hex(&Sha256::digest(String::from_iter(letters))))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Where people reach a shared editor, as their browsers name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    secure: bool,
    /// The host, with the port unless it is the usual one.
    host: String,
}

impl Address {
    /// An address that browsers reach over TLS, or one of this machine, to
    /// try it out.
    pub fn parse(text: &str) -> Result<Address, String> {
        let wrong = |why: &str| format!("“{text}” is no address to share an editor at: {why}");
        let uri: Uri = text.parse().map_err(|_| wrong("it looks like https://reqman.example.org"))?;
        let host = uri.authority().map(|a| a.as_str()).filter(|a| !a.contains('@'));
        let (Some(scheme), Some(host)) = (uri.scheme_str(), host) else {
            return Err(wrong("it looks like https://reqman.example.org"));
        };
        if uri.path().len() > 1 || uri.query().is_some() {
            return Err(wrong("the editor takes the whole host, so nothing follows it"));
        }
        let secure = scheme == "https";
        if !secure && !(scheme == "http" && is_this_machine(host)) {
            return Err(wrong("without https, anybody on the way reads the passwords"));
        }
        Ok(Address { secure, host: usual(host, secure) })
    }

    /// Whether a browser went to this address, by the host that it names.
    pub fn is(&self, host: &str) -> bool {
        usual(host, self.secure) == self.host
    }

    /// What a browser sends back with each request, until the session ends.
    /// Without a token, it forgets what it has.
    pub fn cookie(&self, token: Option<&str>) -> String {
        let (name, secure) = (self.cookie_name(), if self.secure { "; Secure" } else { "" });
        let (token, age) = token.map_or(("", 0), |t| (t, LONGEST.as_secs()));
        format!("{name}={token}; Path=/; Max-Age={age}; HttpOnly; SameSite=Lax{secure}")
    }

    /// The token in what a browser sent back.
    pub fn token<'a>(&self, cookies: impl Iterator<Item = &'a str>) -> Option<&'a str> {
        let name = self.cookie_name();
        cookies.flat_map(|c| c.split(';')).find_map(|c| c.trim().strip_prefix(name)?.strip_prefix('='))
    }

    fn cookie_name(&self) -> &'static str {
        // No other host, and no page without TLS, can set one of this name.
        if self.secure { "__Host-reqman" } else { "reqman" }
    }
}

impl fmt::Display for Address {
    /// As a browser names the origin of a page there.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}://{}", if self.secure { "https" } else { "http" }, self.host)
    }
}

/// A host without the port that goes without saying.
fn usual(host: &str, secure: bool) -> String {
    let host = host.to_ascii_lowercase();
    host.strip_suffix(if secure { ":443" } else { ":80" }).map(str::to_string).unwrap_or(host)
}

/// Whether a host, with or without a port, is a name that a machine has for
/// itself.
pub fn is_this_machine(host: &str) -> bool {
    let bare = match host.rsplit_once(':') {
        Some((bare, port)) if port.bytes().all(|b| b.is_ascii_digit()) => bare,
        _ => host,
    };
    ["localhost", "127.0.0.1", "[::1]"].iter().any(|h| bare.eq_ignore_ascii_case(h))
}

/// How long a session lasts, however much it is used.
const LONGEST: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// How many sessions somebody has at a time. The one left longest goes first.
const SESSIONS: usize = 16;

/// Somebody signed in, on one device.
struct Open {
    name: String,
    /// The digest of the password that they signed in with.
    password: String,
    since: SystemTime,
    used: SystemTime,
}

/// The door of a shared editor.
pub struct Access {
    address: Address,
    users: Users,
    /// How long a session lasts that nobody uses.
    idle: Duration,
    /// The open sessions, by the digest of the token that a browser shows.
    open: Mutex<HashMap<String, Open>>,
}

impl Access {
    pub fn new(address: Address, users: Users, idle: Duration) -> Access {
        Access { address, users, idle, open: Mutex::new(HashMap::new()) }
    }

    pub fn address(&self) -> &Address {
        &self.address
    }

    pub fn users(&self) -> &Users {
        &self.users
    }

    /// Signs somebody in, if name and password are theirs. The token is what
    /// their browser shows from then on.
    pub fn enter(&self, name: &str, password: &str, now: SystemTime) -> Result<Option<(String, User)>, String> {
        let (given, Ok(name)) = (digest(password), named(name)) else { return Ok(None) };
        // How long it takes to compare digests tells nothing of a password.
        let Some(user) = self.users.find(&name)?.filter(|u| u.password == given) else { return Ok(None) };
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|e| format!("no random numbers: {e}"))?;
        let token = hex(&bytes);
        let mut open = self.open();
        open.retain(|_, o| self.lasts(o, now));
        let mut own: Vec<_> = open.iter().filter(|(_, o)| o.name == name).map(|(t, o)| (o.used, t.clone())).collect();
        own.sort();
        for (_, oldest) in own.iter().take((own.len() + 1).saturating_sub(SESSIONS)) {
            open.remove(oldest);
        }
        open.insert(kept(&token), Open { name, password: given, since: now, used: now });
        Ok(Some((token, user)))
    }

    /// Who shows a token, as the list has them now. `active` says whether
    /// they did something, rather than their page by itself.
    pub fn who(&self, token: &str, now: SystemTime, active: bool) -> Result<Option<User>, String> {
        let token = kept(token);
        let Some((name, password)) = self.open().get(&token).map(|o| (o.name.clone(), o.password.clone())) else {
            return Ok(None);
        };
        // Someone taken off the list, or with a new password, signed in
        // before that.
        let user = self.users.find(&name)?.filter(|u| u.password == password);
        let mut open = self.open();
        let Some(o) = open.get_mut(&token) else { return Ok(None) };
        if user.is_none() || !self.lasts(o, now) {
            open.remove(&token);
            return Ok(None);
        }
        if active {
            o.used = o.used.max(now);
        }
        Ok(user)
    }

    /// Ends the session of a token.
    pub fn leave(&self, token: &str) {
        self.open().remove(&kept(token));
    }

    fn lasts(&self, o: &Open, now: SystemTime) -> bool {
        // A clock that was set back makes nobody's session older.
        let past = |at: SystemTime| now.duration_since(at).unwrap_or_default();
        past(o.used) <= self.idle && past(o.since) <= LONGEST
    }

    fn open(&self) -> MutexGuard<'_, HashMap<String, Open>> {
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// How a token is kept: whoever reads this program's memory has none to show.
fn kept(token: &str) -> String {
    hex(&Sha256::digest(token))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: Duration = Duration::from_secs(60 * 60);

    fn access(dir: &tempfile::TempDir) -> Access {
        let users = Users::at(dir.path().join("data/users.toml"), "/doc/main.tex".into());
        Access::new(Address::parse("https://reqman.example.org").unwrap(), users, 12 * HOUR)
    }

    #[test]
    fn a_password_is_drawn_and_read_as_people_type_it() {
        let password = draw().unwrap();
        assert_eq!(password.len(), 23);
        assert!(password.split('-').all(|g| g.len() == 5), "{password}");
        assert_ne!(password, draw().unwrap());
        let typed = digest("10abc-defgh-jkmnp-qrstv");
        for same in ["1OABC DEFGH JKMNP QRSTV", " loabcdefghjkmnpqrstv ", "i0abc-defgh-jkmnp-qrstv"] {
            assert_eq!(digest(same), typed, "{same}");
        }
        assert_ne!(digest("10abc-defgh-jkmnp-qrstw"), typed);
    }

    #[test]
    fn the_list_is_its_user_s_alone_and_holds_no_password() {
        let dir = tempfile::tempdir().unwrap();
        let a = access(&dir);
        assert!(a.users.list().unwrap().is_empty());
        let password = a.users.add(" Maria", Role::Author).unwrap();
        a.users.add("john@example.org", Role::Reader).unwrap();
        assert!(a.users.add("maria", Role::Reader).unwrap_err().contains("already"));
        for wrong in ["", "two words", "joão", "a/b", "\u{1b}[2J", &"x".repeat(65)] {
            assert!(a.users.add(wrong, Role::Reader).is_err(), "{wrong}");
        }
        let text = std::fs::read_to_string(a.users.file()).unwrap();
        assert!(text.contains("name = \"maria\"\nrole = \"author\""), "{text}");
        assert!(!text.contains(&password) && !text.contains(&password[..5]), "{text}");
        #[cfg(unix)]
        for (path, mode) in [(a.users.file(), 0o600), (a.users.file().parent().unwrap(), 0o700)] {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(path).unwrap().permissions().mode() & 0o777, mode, "{}", path.display());
        }
        // Another specification has its own.
        let other = Users::at(a.users.file().to_path_buf(), "/other/main.tex".into());
        assert!(other.list().unwrap().is_empty());
        other.add("maria", Role::Reader).unwrap();
        other.remove("maria").unwrap();
        a.users.set_role("john@example.org", Role::Author).unwrap();
        let roles: Vec<_> = a.users.list().unwrap().into_iter().map(|u| (u.name, u.role)).collect();
        assert_eq!(roles, [("maria".to_string(), Role::Author), ("john@example.org".to_string(), Role::Author)]);
        assert!(a.users.remove("nobody").unwrap_err().contains("is no user of /doc/main.tex"));
    }

    #[test]
    fn who_signs_in_is_known_until_the_list_says_otherwise() {
        let dir = tempfile::tempdir().unwrap();
        let (a, now) = (access(&dir), SystemTime::now());
        let password = a.users.add("maria", Role::Reader).unwrap();
        let who = |token: &str| a.who(token, now, true).unwrap().map(|u| u.role);
        for (name, wrong) in [("maria", "wrong"), ("maria", ""), ("mary", &password), ("", &password), ("a b", "x")] {
            assert!(a.enter(name, wrong, now).unwrap().is_none(), "{name}");
        }
        let enter = |password: &str| a.enter("Maria ", password, now).unwrap().expect("the right password").0;
        let (phone, desk) = (enter(&password), enter(&password.to_uppercase()));
        assert_ne!(phone, desk);
        assert_eq!(
            (who(&phone), who(&desk), who(""), who("nonsense")),
            (Some(Role::Reader), Some(Role::Reader), None, None)
        );
        // What the program keeps opens nothing.
        let stored: Vec<String> = a.open().keys().cloned().collect();
        assert!(stored.iter().all(|s| who(s).is_none() && *s != phone));

        a.users.set_role("maria", Role::Author).unwrap();
        assert_eq!(who(&phone), Some(Role::Author));
        a.leave(&phone);
        assert_eq!((who(&phone), who(&desk)), (None, Some(Role::Author)));
        let password = a.users.renew("maria").unwrap();
        assert_eq!(who(&desk), None);
        let again = enter(&password);
        a.users.remove("maria").unwrap();
        assert_eq!(who(&again), None);
        // Nor does the name come back with the same session.
        a.users.add("maria", Role::Reader).unwrap();
        assert_eq!(who(&again), None);
    }

    #[test]
    fn a_session_ends_when_nobody_uses_it() {
        let dir = tempfile::tempdir().unwrap();
        let (a, start) = (access(&dir), SystemTime::now());
        let password = a.users.add("maria", Role::Reader).unwrap();
        let enter = |now| a.enter("maria", &password, now).unwrap().unwrap().0;
        let token = enter(start);
        let who = |token: &str, hours: u32, active| a.who(token, start + HOUR * hours, active).unwrap().is_some();
        // Its page alone, left open, keeps no session.
        assert!(who(&token, 10, true) && who(&token, 20, false));
        assert!(!who(&token, 23, false) && !who(&token, 20, true));
        // However much it is used, it does not last for ever.
        let token = enter(start);
        assert!((0..=72).all(|n| who(&token, n * 10, true)));
        assert!(!who(&token, 721, true));
        // A clock that goes back ends none.
        let token = enter(start);
        assert!(a.who(&token, start - HOUR * 1000, true).unwrap().is_some() && who(&token, 12, true));
        a.leave(&token);
        // Somebody's last ones stay.
        let tokens: Vec<String> = (0..20).map(|n| enter(start + Duration::from_secs(n))).collect();
        let open = tokens.iter().filter(|t| who(t, 1, false)).count();
        assert!(open == SESSIONS && who(&tokens[19], 1, false) && !who(&tokens[0], 1, false), "{open}");
    }

    #[test]
    fn a_list_that_cannot_be_read_lets_nobody_in() {
        let dir = tempfile::tempdir().unwrap();
        let (a, now) = (access(&dir), SystemTime::now());
        let password = a.users.add("maria", Role::Reader).unwrap();
        let (token, _) = a.enter("maria", &password, now).unwrap().unwrap();
        let text = std::fs::read_to_string(a.users.file()).unwrap();
        for wrong in [text.replace("reader", "king"), text.replace("name", "nam"), format!("{text}\nadmin = true")] {
            std::fs::write(a.users.file(), wrong).unwrap();
            assert!(a.who(&token, now, true).unwrap_err().contains("users.toml"));
            assert!(a.enter("maria", &password, now).is_err() && a.users.add("john", Role::Reader).is_err());
        }
        std::fs::write(a.users.file(), text).unwrap();
        assert!(a.who(&token, now, true).unwrap().is_some());
    }

    #[test]
    fn an_address_is_a_whole_host_behind_tls() {
        let a = Address::parse("https://Reqman.Example.org:443/").unwrap();
        assert_eq!(a.to_string(), "https://reqman.example.org");
        assert!(a.is("reqman.example.org") && a.is("REQMAN.example.org:443"));
        assert!(!a.is("reqman.example.org:80") && !a.is("example.org") && !a.is("127.0.0.1:7313") && !a.is(""));
        let other = Address::parse("https://host.example:8443").unwrap();
        assert!(other.is("host.example:8443") && !other.is("host.example"));
        let local = Address::parse("http://localhost:7399").unwrap();
        assert!(local.is("localhost:7399") && !local.cookie(Some("t")).contains("Secure"));
        for wrong in [
            "reqman.example.org",
            "http://reqman.example.org",
            "http://localhost.example.org",
            "https://reqman.example.org/editor",
            "https://reqman.example.org/?a=b",
            "https://someone@reqman.example.org",
            "ftp://127.0.0.1",
            "https://",
            "",
        ] {
            assert!(Address::parse(wrong).is_err(), "{wrong}");
        }
        assert!(["localhost", "127.0.0.1:7313", "[::1]:80", "LOCALHOST:1"].iter().all(|h| is_this_machine(h)));
        assert!(
            ["", "10.0.0.1", "localhost.evil.org", "evil.org:7313", "127.0.0.1.evil.org"]
                .iter()
                .all(|h| !is_this_machine(h))
        );
    }

    #[test]
    fn a_browser_shows_its_token_to_this_address_alone() {
        let a = Address::parse("https://reqman.example.org").unwrap();
        let cookie = a.cookie(Some("abc"));
        assert_eq!(cookie, "__Host-reqman=abc; Path=/; Max-Age=2592000; HttpOnly; SameSite=Lax; Secure");
        assert!(a.cookie(None).starts_with("__Host-reqman=; Path=/; Max-Age=0;"));
        for (sent, token) in [
            (vec!["__Host-reqman=abc"], Some("abc")),
            (vec!["theme=dark; __Host-reqman=abc; x=y"], Some("abc")),
            (vec!["theme=dark", "__Host-reqman=abc"], Some("abc")),
            (vec!["reqman=abc", "x__Host-reqman=abc; __Host-reqmanx=abc"], None),
            (vec![], None),
        ] {
            assert_eq!(a.token(sent.iter().copied()), token, "{sent:?}");
        }
    }
}
