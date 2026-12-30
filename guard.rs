// Only active when the user has opted into recycling. Compare bytes with
// what the decoder actually sent, not a snapshot taken after publication.
use super::*;
type Handle = *mut c_void;
#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(
        h: *mut Handle,
        name: *const u16,
        imp: *const u16,
        flags: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(h: Handle, flags: u32) -> i32;
    fn BCryptCreateHash(
        a: Handle,
        h: *mut Handle,
        obj: Handle,
        len: u32,
        key: Handle,
        n: u32,
        flags: u32,
    ) -> i32;
    fn BCryptHashData(h: Handle, p: *const u8, n: u32, flags: u32) -> i32;
    fn BCryptFinishHash(h: Handle, p: *mut u8, n: u32, flags: u32) -> i32;
    fn BCryptDestroyHash(h: Handle) -> i32;
}
struct Hash(Handle);
impl Drop for Hash {
    fn drop(&mut self) {
        unsafe {
            BCryptDestroyHash(self.0);
        }
    }
}
fn require(ok: bool) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}
impl Hash {
    fn new(a: Handle) -> io::Result<Self> {
        let mut h = std::ptr::null_mut();
        unsafe {
            require(
                BCryptCreateHash(
                    a,
                    &mut h,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    0,
                ) == 0,
            )?;
        }
        Ok(Self(h))
    }
    fn update(&self, data: &[u8]) -> io::Result<()> {
        unsafe { require(BCryptHashData(self.0, data.as_ptr(), data.len() as u32, 0) == 0) }
    }
    fn digest(self) -> io::Result<[u8; 32]> {
        let mut bytes = [0; 32];
        unsafe {
            require(BCryptFinishHash(self.0, bytes.as_mut_ptr(), 32, 0) == 0)?;
        }
        Ok(bytes)
    }
}
pub(super) struct Proof {
    provider: Handle,
    active: Option<Hash>,
    expected: HashMap<PathBuf, [u8; 32]>,
}
impl Drop for Proof {
    fn drop(&mut self) {
        self.active.take();
        unsafe {
            BCryptCloseAlgorithmProvider(self.provider, 0);
        }
    }
}
impl Proof {
    pub fn new() -> Option<Self> {
        let mut provider = std::ptr::null_mut();
        if unsafe {
            BCryptOpenAlgorithmProvider(
                &mut provider,
                wide(Path::new("SHA256")).as_ptr(),
                std::ptr::null(),
                0,
            )
        } != 0
        {
            return None;
        }
        Some(Self {
            provider,
            active: None,
            expected: HashMap::new(),
        })
    }
    pub fn begin(&mut self) -> io::Result<()> {
        self.active = Some(Hash::new(self.provider)?);
        Ok(())
    }
    pub fn write(&mut self, b: &[u8]) -> io::Result<()> {
        self.active
            .as_ref()
            .ok_or(io::ErrorKind::InvalidData)?
            .update(b)
    }
    pub fn finish(&mut self, path: &Path) -> io::Result<()> {
        let h = self.active.take().ok_or(io::ErrorKind::InvalidData)?;
        self.expected.insert(path.to_owned(), h.digest()?);
        Ok(())
    }
    // Keep output leases until the caller has finished its Shell decision.
    pub fn verify(&self, s: &State, from: &Path, to: &Path) -> io::Result<Vec<File>> {
        let mut leases = Vec::new();
        let mut buf = vec![0; 131072];
        let mut budget = s.limit;
        let mut count = 0;
        let mut files = 0;
        for original in &s.order {
            let Ok(tail) = original.strip_prefix(from) else {
                continue;
            };
            let path = if tail.as_os_str().is_empty() {
                to.to_owned()
            } else {
                to.join(tail)
            };
            require(stopped(s) == 0 && plain(&path))?;
            let id = s.owned[original];
            let mut f = OpenOptions::new()
                .read(true)
                .share_mode(1)
                .custom_flags(0x02200000)
                .open(&path)?;
            require(identity(&f, id.dir)? == id)?;
            if id.dir {
                for child in fs::read_dir(&path)? {
                    require(s.owned.contains_key(&original.join(child?.file_name())))?;
                    count += 1;
                }
            } else {
                files += 1;
                let h = Hash::new(self.provider)?;
                let mut remaining = f.metadata()?.len();
                require(remaining <= budget)?;
                budget -= remaining;
                while remaining != 0 {
                    require(stopped(s) == 0)?;
                    let n = f.read(&mut buf)?;
                    require(n != 0 && (n as u64) <= remaining)?;
                    h.update(&buf[..n])?;
                    remaining -= n as u64;
                }
                require(self.expected.get(original) == Some(&h.digest()?))?;
                if let Some(zone) = &s.zone {
                    let mut stream = OpenOptions::new()
                        .read(true)
                        .share_mode(1)
                        .open(ads(&path))?;
                    require(stream.metadata()?.len() == zone.len() as u64)?;
                    stream.read_exact(&mut buf[..zone.len()])?;
                    require(&buf[..zone.len()] == zone)?;
                    leases.push(stream);
                }
            }
            leases.push(f);
        }
        require(
            files == self.expected.len()
                && count + 1 == s.order.len() - usize::from(from != s.stage),
        )?;
        // Enumerating a directory does not freeze its children. After all
        // payloads and zone streams have been checked, compare the entire
        // published tree again while the original leases are still held.
        // Visit parents last. Any lookup or enumeration error vetoes recycling.
        let mut seen = 0usize;
        for original in s.order.iter().rev() {
            let id = s.owned[original];
            if !id.dir {
                continue;
            }
            let Ok(tail) = original.strip_prefix(from) else {
                continue;
            };
            let path = if tail.as_os_str().is_empty() {
                to.to_owned()
            } else {
                to.join(tail)
            };
            require(stopped(s) == 0 && matches_id(&path, id))?;
            for child in fs::read_dir(&path)? {
                let child = child?;
                let expected = s
                    .owned
                    .get(&original.join(child.file_name()))
                    .ok_or(io::ErrorKind::InvalidData)?;
                require(matches_id(&child.path(), *expected))?;
                seen += 1;
            }
        }
        require(seen == count)?;
        Ok(leases)
    }
}
#[no_mangle]
pub unsafe extern "system" fn release_output(p: *mut c_void) {
    if !p.is_null() {
        drop(Box::from_raw(p as *mut Vec<File>));
    }
}
