use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Component, Path, PathBuf};

use bzip2::bufread::BzDecoder;
use flate2::read::GzDecoder;

use super::error::{Error, Result};

/// 解压上限：离线包是用户随便拖进来的，防 zip 炸弹与路径穿越。
const MAX_ENTRIES: usize = 200_000;
const MAX_TOTAL_BYTES: u64 = 8 * 1024 * 1024 * 1024;

pub fn extract(archive: &Path, dest: &Path) -> Result<Extracted> {
    let name = archive.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    if name.ends_with(".zip") {
        extract_zip(archive, dest)
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        extract_tar_gz(archive, dest)
    } else if name.ends_with(".tar.bz2") || name.ends_with(".tbz2") {
        extract_tar_bz2(archive, dest)
    } else if name.ends_with(".tar.xz") || name.ends_with(".tar.zst") || name.ends_with(".7z") {
        Err(Error::Unsupported(format!(
            "{} 这种压缩包暂时打不开，请换成 .zip 或 .tar.gz",
            archive.display()
        )))
    } else {
        Err(Error::Unsupported(format!(
            "认不出 {} 是什么压缩包",
            archive.display()
        )))
    }
}

#[derive(Debug, Clone)]
pub struct Extracted {
    pub files: usize,
    pub bytes: u64,
    pub top_level_dir: Option<PathBuf>,
}

fn safe_join(base: &Path, raw: &str) -> Result<PathBuf> {
    checked_destination(base, Path::new(raw))
}

fn checked_destination(base: &Path, rel: &Path) -> Result<PathBuf> {
    let raw = rel.display();
    if rel.is_absolute() || rel.has_root() {
        return Err(Error::Detail(format!("压缩包里有个绝对路径 {raw}，为安全起见停住了")));
    }
    let mut out = base.to_path_buf();
    for c in rel.components() {
        match c {
            Component::Normal(part) => {
                if cfg!(windows) && (part.to_string_lossy().contains(':') || part.to_string_lossy().ends_with(['.', ' '])) {
                    return Err(Error::Detail(format!("压缩包里有个 Windows 路径不支持的名称：{raw}")));
                }
                out.push(part);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                return Err(Error::Detail(format!(
                    "压缩包里有个 {raw} 想跑到目录外面去，为安全起见停住了"
                )));
            }
            other => {
                return Err(Error::Detail(format!("压缩包里有个不认识的写法：{other:?}")));
            }
        }
    }
    Ok(out)
}

fn note_top(tops: &mut Vec<PathBuf>, raw: &str) {
    if let Some(first) = Path::new(raw).components().next() {
        let comp = PathBuf::from(first.as_os_str());
        if !tops.contains(&comp) && tops.len() < 2 {
            tops.push(comp);
        }
    }
}

fn extract_zip(archive: &Path, dest: &Path) -> Result<Extracted> {
    let file = File::open(archive)
        .map_err(|e| Error::Io(format!("打不开 {}：{e}", archive.display())))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| Error::Detail(format!("这个 zip 包读不了：{e}")))?;

    std::fs::create_dir_all(dest)?;
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut tops = Vec::new();

    for i in 0..zip.len() {
        if i >= MAX_ENTRIES {
            return Err(Error::Detail("压缩包里的文件多得不正常，停住了".to_string()));
        }
        let mut entry = zip
            .by_index(i)
            .map_err(|e| Error::Detail(format!("解压卡住：{e}")))?;
        let name = entry.name().to_string();
        let is_dir = entry.is_dir();
        let path = safe_join(dest, &name)?;
        note_top(&mut tops, &name);

        if is_dir {
            std::fs::create_dir_all(path)?;
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let size = entry.size();
        if bytes + size > MAX_TOTAL_BYTES {
            return Err(Error::Detail("解压出来太大了，为安全起见停住了".to_string()));
        }
        let mut out = File::create(&path)?;
        let written = io::copy(&mut entry, &mut out)
            .map_err(|e| Error::Io(format!("写 {} 失败：{e}", path.display())))?;
        bytes += written;
        files += 1;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Some(mode) = entry.unix_mode() {
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode));
            }
        }
    }

    Ok(Extracted {
        files,
        bytes,
        top_level_dir: pick_top(tops),
    })
}

fn extract_tar_gz(archive: &Path, dest: &Path) -> Result<Extracted> {
    let file = open(archive)?;
    // 流式解压，tar 不需要随机读，所以不用先把整包落地。
    let mut tar = tar::Archive::new(GzDecoder::new(file));
    tar.set_preserve_permissions(true);
    tar.set_unpack_xattrs(false);
    extract_tar(&mut tar, dest)
}

/// PyPy 在 macOS/Linux 上发的是 .tar.bz2，只有 Windows 用 zip。
fn extract_tar_bz2(archive: &Path, dest: &Path) -> Result<Extracted> {
    let file = open(archive)?;
    let mut tar = tar::Archive::new(BzDecoder::new(BufReader::new(file)));
    tar.set_preserve_permissions(true);
    tar.set_unpack_xattrs(false);
    extract_tar(&mut tar, dest)
}

fn open(archive: &Path) -> Result<File> {
    File::open(archive).map_err(|e| Error::Io(format!("打不开 {}：{e}", archive.display())))
}

fn extract_tar<R: Read>(tar: &mut tar::Archive<R>, dest: &Path) -> Result<Extracted> {
    std::fs::create_dir_all(dest)?;
    let root = dest.canonicalize()?;
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut tops = Vec::new();
    let mut symlinks = Vec::new();

    for (i, entry) in tar.entries()?.enumerate() {
        if i >= MAX_ENTRIES {
            return Err(Error::Detail("压缩包里的文件多得不正常，停住了".to_string()));
        }
        let mut entry = entry?;
        let relative = entry.path()?.into_owned();
        let path = checked_destination(&root, &relative)?;
        if std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_symlink()) {
            return Err(Error::Detail(format!("压缩包试图重复使用链接路径：{}", relative.display())));
        }
        note_top(&mut tops, &relative.to_string_lossy());
        let kind = entry.header().entry_type();
        if !(kind.is_dir() || kind.is_file() || kind.is_symlink() || kind.is_hard_link()) {
            continue;
        }
        if kind.is_symlink() || kind.is_hard_link() {
            let target = entry.link_name()?.ok_or_else(|| Error::Detail("压缩包内的链接缺少目标".into()))?;
            if kind.is_symlink() {
                validate_symlink_target(&relative, &target)?;
                symlinks.push(path);
            } else {
                checked_destination(&root, &target)?;
            }
        }
        if kind.is_file() {
            let size = entry.size();
            if size > MAX_TOTAL_BYTES - bytes {
                return Err(Error::Detail("解压出来太大了，为安全起见停住了".into()));
            }
            bytes += size;
        }
        entry.set_mask(0o7000);
        if !entry.unpack_in(&root)? {
            return Err(Error::Detail(format!("压缩包内的路径无法安全解压：{}", relative.display())));
        }
        if !kind.is_dir() {
            files += 1;
        }
    }
    // Verify the final targets after extraction so forward references and internal
    // link chains work, while external or dangling links never reach installation.
    for link in symlinks {
        if !link.canonicalize().is_ok_and(|target| target.starts_with(&root)) {
            return Err(Error::Detail(format!("压缩包内的链接没有指向有效的内部文件：{}", link.display())));
        }
    }

    Ok(Extracted {
        files,
        bytes,
        top_level_dir: pick_top(tops),
    })
}

fn validate_symlink_target(location: &Path, target: &Path) -> Result<()> {
    let mut depth = location.parent().map_or(0, |parent| {
        parent.components().filter(|c| matches!(c, Component::Normal(_))).count()
    });
    for component in target.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir if depth > 0 => depth -= 1,
            _ => return Err(Error::Detail(format!("压缩包内的链接超出目标目录：{}", location.display()))),
        }
    }
    Ok(())
}

fn pick_top(mut tops: Vec<PathBuf>) -> Option<PathBuf> {
    if tops.len() == 1 {
        Some(tops.remove(0))
    } else {
        None
    }
}

/// 在解压结果里找到真正的载荷根：按插件给出的相对路径候选逐个试。
pub fn locate_payload_root(scanned: &Path, rel_candidates: &[PathBuf]) -> Option<PathBuf> {
    for rel in rel_candidates {
        // 先看 scanned 根下，再看唯一的那个子目录里。
        for base in candidate_bases(scanned) {
            if base.join(rel).exists() {
                return Some(base);
            }
        }
    }
    None
}

fn candidate_bases(scanned: &Path) -> Vec<PathBuf> {
    let mut out = vec![scanned.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(scanned) {
        let dirs: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|e| e.path())
            .collect();
        if dirs.len() == 1 {
            out.push(dirs[0].clone());
        }
    }
    out
}

/// 把 tar/zip 里的一层包裹目录去掉后挪到目标位置。
pub fn move_payload(from: &Path, to: &Path) -> Result<()> {
    validate_payload_links(from)?;
    if to.exists() {
        let _ = std::fs::remove_dir_all(to);
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(from, to).or_else(|_| {
        // 跨盘（数据目录和网络盘/不同分区）时改名会失败，退回复制。
        copy_tree(from, to).map(|_| ())
    })
}

fn validate_payload_links(from: &Path) -> Result<()> {
    let root = from.canonicalize()?;
    let mut pending = vec![root.clone()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_symlink() {
                let relative = path.strip_prefix(&root).map_err(|e| Error::Detail(e.to_string()))?;
                validate_symlink_target(relative, &std::fs::read_link(&path)?)?;
                if !path.canonicalize().is_ok_and(|target| target.starts_with(&root)) {
                    return Err(Error::Detail(format!("安装目录内的链接无法保留：{}", path.display())));
                }
            } else if kind.is_dir() {
                pending.push(path);
            }
        }
    }
    Ok(())
}

pub fn copy_tree(from: &Path, to: &Path) -> Result<u64> {
    let mut copied = 0u64;
    std::fs::create_dir_all(to)?;
    let mut stack = vec![(from.to_path_buf(), to.to_path_buf())];
    while let Some((dir, dest_dir)) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let src = entry.path();
            let dst = dest_dir.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                let target = std::fs::read_link(&src)?;
                #[cfg(unix)]
                std::os::unix::fs::symlink(&target, &dst)?;
                #[cfg(windows)]
                {
                    use std::os::windows::fs::FileTypeExt;
                    if kind.is_symlink_dir() {
                        std::os::windows::fs::symlink_dir(&target, &dst)?;
                    } else {
                        std::os::windows::fs::symlink_file(&target, &dst)?;
                    }
                }
                copied += 1;
            } else if kind.is_dir() {
                std::fs::create_dir_all(&dst)?;
                stack.push((src, dst));
            } else {
                if let Some(parent) = dst.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&src, &dst)?;
                copied += 1;
            }
        }
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tar_extracts_a_nested_runtime() {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o755);
        header.set_size(7);
        builder.append_data(&mut header, "runtime/bin/tool", &b"runtime"[..]).unwrap();
        let data = builder.into_inner().unwrap();
        let root = std::env::temp_dir().join(format!("envswitch-tar-test-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dest = root.join("staging");
        let result = extract_tar(&mut tar::Archive::new(data.as_slice()), &dest).unwrap();
        assert_eq!((result.files, result.bytes), (1, 7));
        let installed = root.join("installed");
        move_payload(&dest.join("runtime"), &installed).unwrap();
        assert_eq!(std::fs::read(installed.join("bin/tool")).unwrap(), b"runtime");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fallback_copy_keeps_nested_paths_and_empty_directories() {
        let root = std::env::temp_dir().join(format!("envswitch-copy-test-{}-{}", std::process::id(), super::super::util::timestamp()));
        let source = root.join("source");
        let dest = root.join("dest");
        std::fs::create_dir_all(source.join("bin/empty")).unwrap();
        std::fs::create_dir_all(source.join("lib")).unwrap();
        std::fs::write(source.join("bin/mysql.exe"), b"exe").unwrap();
        std::fs::write(source.join("bin/same.dll"), b"bin").unwrap();
        std::fs::write(source.join("lib/same.dll"), b"lib").unwrap();
        assert_eq!(copy_tree(&source, &dest).unwrap(), 3);
        assert_eq!(std::fs::read(dest.join("bin/mysql.exe")).unwrap(), b"exe");
        assert_eq!(std::fs::read(dest.join("bin/same.dll")).unwrap(), b"bin");
        assert_eq!(std::fs::read(dest.join("lib/same.dll")).unwrap(), b"lib");
        assert!(dest.join("bin/empty").is_dir());
        assert!(!dest.join("mysql.exe").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}

/// 读取包内某个文本文件的前若干字节，用于校验离线包的类型。
pub fn peek_first_bytes(path: &Path, n: usize) -> Result<Vec<u8>> {
    let mut f = File::open(path)?;
    let mut buf = vec![0u8; n];
    let read = f.read(&mut buf)?;
    buf.truncate(read);
    Ok(buf)
}
