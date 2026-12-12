//! Always derive identity from the handle that supplies the text.
use std::{fs::File, io, path::Path};

#[cfg(unix)]
pub(super) fn open(path: &Path) -> io::Result<(File, u64, u64)> {
    use rustix::fs::{Mode, OFlags};
    use std::os::unix::fs::MetadataExt;
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK;
    #[cfg(target_os = "linux")]
    let fd = rustix::fs::openat2(
        rustix::fs::CWD,
        path,
        flags,
        Mode::empty(),
        rustix::fs::ResolveFlags::NO_SYMLINKS,
    )?;
    #[cfg(target_os = "macos")]
    let fd = {
        use rustix::fs::{open, openat};
        use std::path::Component;
        if !path.is_absolute() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut parent = open("/", flags | OFlags::DIRECTORY, Mode::empty())?;
        for component in path.components().skip(1) {
            let Component::Normal(name) = component else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            parent = openat(&parent, name, flags | OFlags::NOFOLLOW, Mode::empty())?;
        }
        parent
    };
    let file = File::from(fd);
    let info = file.metadata()?;
    Ok((file, info.dev(), info.ino()))
}

#[cfg(windows)]
pub(super) fn open(path: &Path) -> io::Result<(File, u64, u64)> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    const REPARSE_POINT: u32 = 0x400;
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    for ancestor in path.ancestors() {
        if ancestor.symlink_metadata()?.file_attributes() & REPARSE_POINT != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    let file = File::options()
        .read(true)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)?;
    if file.metadata()?.file_attributes() & REPARSE_POINT != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let info = winapi_util::file::information(&file)?;
    Ok((file, info.volume_serial_number(), info.file_index()))
}
