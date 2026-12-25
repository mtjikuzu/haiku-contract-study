//! The store's folders and documents. Every location is kept as the list of real names from the
//! store root, and a link is only ever followed here, so `..` is always the real parent folder and
//! nothing outside the root can be reached. One `Store` serves one command, so it has its own budget
//! of links to follow.

use crate::contract::{parse_link_text, DocError, Part};
use std::fs::{self, Metadata, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// One command follows at most this many links.
const MAX_LINKS: u32 = 8;

/// A location in the store: real folder names from the root.
type Loc = Vec<String>;

pub struct Store {
    root: PathBuf,
    links_left: u32,
}

fn io_err(e: std::io::Error) -> DocError {
    match e.kind() {
        ErrorKind::NotFound => DocError::Missing,
        _ => DocError::Io,
    }
}

impl Store {
    pub fn new(root: &str) -> Store {
        Store { root: PathBuf::from(root), links_left: MAX_LINKS }
    }

    fn full(&self, loc: &[String]) -> PathBuf {
        let mut p = self.root.clone();
        p.extend(loc.iter());
        p
    }

    /// The entry at `loc` itself. A link is not followed.
    fn stat(&self, loc: &[String]) -> Result<Option<Metadata>, DocError> {
        match fs::symlink_metadata(self.full(loc)) {
            Ok(m) => Ok(Some(m)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(DocError::Io),
        }
    }

    fn is_dir(&self, loc: &[String]) -> Result<bool, DocError> {
        Ok(matches!(self.stat(loc)?, Some(m) if m.is_dir()))
    }

    /// The location `loc` finally designates: a link is followed until a non-link (or a missing
    /// entry) is reached. The result is never a link.
    fn settle(&mut self, loc: Loc) -> Result<Loc, DocError> {
        if loc.is_empty() { return Ok(loc); }
        match self.stat(&loc)? {
            Some(m) if m.file_type().is_symlink() => self.follow(&loc),
            _ => Ok(loc),
        }
    }

    /// Follow the link at `loc` (already known to be a link) and return where its text leads.
    /// Each part is walked from the folder the link is in, using the same rules as everywhere else.
    fn follow(&mut self, loc: &[String]) -> Result<Loc, DocError> {
        if self.links_left == 0 { return Err(DocError::Refused); }
        self.links_left -= 1;
        let text = fs::read_link(self.full(loc))
            .map_err(io_err)?
            .into_os_string()
            .into_string()
            .map_err(|_| DocError::Refused)?;
        let parts = parse_link_text(&text)?;
        let n = parts.len();
        let mut cur: Loc = loc[..loc.len() - 1].to_vec();
        for (i, part) in parts.into_iter().enumerate() {
            match part {
                Part::Here => {}
                Part::Up => { cur.pop().ok_or(DocError::Refused)?; }
                Part::Name(name) => {
                    cur.push(name);
                    cur = self.settle(cur)?;
                    if i + 1 < n && !self.is_dir(&cur)? { return Err(DocError::Missing); }
                }
            }
        }
        Ok(cur)
    }

    /// Walk the folder names of a path (every name but the last) from the root. Links are followed.
    /// A missing folder is made when `create` is set; a link never creates anything.
    fn enter_all(&mut self, names: &[String], create: bool) -> Result<Loc, DocError> {
        let mut cur: Loc = Vec::new();
        for name in names {
            cur.push(name.clone());
            match self.stat(&cur)? {
                None if create => {
                    fs::create_dir(self.full(&cur)).map_err(io_err)?;
                }
                None => return Err(DocError::Missing),
                Some(m) if m.file_type().is_symlink() => {
                    cur = self.follow(&cur)?;
                    if !self.is_dir(&cur)? { return Err(DocError::Missing); }
                }
                Some(m) if m.is_dir() => {}
                Some(_) => return Err(DocError::Missing),
            }
        }
        Ok(cur)
    }

    /// `get`: the text of the document, with a link at the end followed.
    pub fn get(&mut self, names: &[String]) -> Result<String, DocError> {
        let (last, dirs) = names.split_last().ok_or(DocError::Refused)?;
        let mut loc = self.enter_all(dirs, false)?;
        loc.push(last.clone());
        let loc = self.settle(loc)?;
        match self.stat(&loc)? {
            Some(m) if m.is_file() => {}
            _ => return Err(DocError::Missing),
        }
        fs::read_to_string(self.full(&loc)).map_err(|_| DocError::Io)
    }

    /// `put`: save `text` and a newline as the document. A link or folder with the name is refused.
    pub fn put(&mut self, names: &[String], text: &str) -> Result<(), DocError> {
        let (last, dirs) = names.split_last().ok_or(DocError::Refused)?;
        let mut loc = self.enter_all(dirs, true)?;
        loc.push(last.clone());
        let existing = match self.stat(&loc)? {
            None => false,
            Some(m) if m.is_file() => true,
            Some(_) => return Err(DocError::Refused),
        };
        let mut opts = OpenOptions::new();
        opts.write(true).truncate(true);
        if existing { opts.create(false); } else { opts.create_new(true); }
        let mut f = opts.open(self.full(&loc)).map_err(io_err)?;
        f.write_all(format!("{text}\n").as_bytes()).map_err(|_| DocError::Io)
    }

    /// `link`: make `names` a symlink holding `target`. Nothing is followed and nothing is created
    /// except the link itself.
    pub fn link(&mut self, names: &[String], target: &str) -> Result<(), DocError> {
        if target.is_empty() || target.starts_with('/') { return Err(DocError::Refused); }
        let (last, dirs) = names.split_last().ok_or(DocError::Refused)?;
        let mut loc = self.enter_all(dirs, false)?;
        loc.push(last.clone());
        if self.stat(&loc)?.is_some() { return Err(DocError::Refused); }
        symlink(target, self.full(&loc)).map_err(|_| DocError::Io)
    }

    /// `move`: rename the entry at `from` to `to`. Links to folders are followed on the way to both,
    /// but the last name of each is taken as it is.
    pub fn move_entry(&mut self, from: &[String], to: &[String]) -> Result<(), DocError> {
        let (flast, fdirs) = from.split_last().ok_or(DocError::Refused)?;
        let mut floc = self.enter_all(fdirs, false)?;
        floc.push(flast.clone());
        let fmeta = self.stat(&floc)?.ok_or(DocError::Missing)?;

        let (tlast, tdirs) = to.split_last().ok_or(DocError::Refused)?;
        let tdir = self.enter_all(tdirs, false)?;
        let mut tloc = tdir.clone();
        tloc.push(tlast.clone());

        if fmeta.is_dir() && tdir.starts_with(&floc) { return Err(DocError::Refused); }
        if self.stat(&tloc)?.is_some() { return Err(DocError::Refused); }
        fs::rename(self.full(&floc), self.full(&tloc)).map_err(|_| DocError::Io)
    }
}
