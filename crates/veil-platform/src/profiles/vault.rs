use super::{Error, Request, Summary, record::Draft};
use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    os::windows::{ffi::OsStringExt, fs::OpenOptionsExt},
    path::PathBuf,
    ptr::null_mut,
    slice,
    time::UNIX_EPOCH,
};
use windows_sys::Win32::{
    Foundation::ERROR_NOT_FOUND,
    Globalization::lstrlenW,
    Security::{
        Credentials::*,
        Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom},
    },
    Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT,
    System::Com::CoTaskMemFree,
    UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath},
};
use zeroize::Zeroizing;

const PREFIX: &str = "VEIL.Draft.v1:";

// CredWriteW replaces existing targets, so serialize the lookup and write across sessions
fn writer_lock() -> Result<File, Error> {
    let mut ptr = null_mut();
    // SAFETY: the shell allocates a terminated path for the current user
    let mut path = unsafe {
        if SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, null_mut(), &mut ptr) < 0 {
            CoTaskMemFree(ptr.cast());
            return Err(Error::Unavailable);
        }
        let name = OsString::from_wide(slice::from_raw_parts(ptr, lstrlenW(ptr) as usize));
        CoTaskMemFree(ptr.cast());
        PathBuf::from(name)
    };
    path.push("VEIL.Draft.lock");
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|_| Error::Unavailable)
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

fn read_all() -> Result<Vec<Draft>, Error> {
    let filter = wide(&format!("{PREFIX}*"));
    let mut count = 0;
    let mut ptr = null_mut();
    // SAFETY: the filter is terminated and all borrowed credentials live until CredFree
    unsafe {
        if CredEnumerateW(filter.as_ptr(), 0, &mut count, &mut ptr) == 0 {
            return if std::io::Error::last_os_error().raw_os_error() == Some(ERROR_NOT_FOUND as i32)
            {
                Ok(Vec::new())
            } else {
                Err(Error::Unavailable)
            };
        }
        let result = if count as usize > super::record::LIMIT {
            Err(Error::Limit)
        } else if ptr.is_null() || count == 0 {
            Err(Error::InvalidRecord)
        } else {
            slice::from_raw_parts(ptr, count as usize)
                .iter()
                .map(|&entry| {
                    let c = &*entry;
                    if c.Type != CRED_TYPE_GENERIC
                        || c.Persist != CRED_PERSIST_LOCAL_MACHINE
                        || c.TargetName.is_null()
                        || c.CredentialBlob.is_null()
                        || !(1..=CRED_MAX_CREDENTIAL_BLOB_SIZE).contains(&c.CredentialBlobSize)
                    {
                        return Err(Error::InvalidRecord);
                    }
                    let name = String::from_utf16(slice::from_raw_parts(
                        c.TargetName,
                        lstrlenW(c.TargetName) as usize,
                    ))
                    .map_err(|_| Error::InvalidRecord)?;
                    let scope = name.strip_prefix(PREFIX).ok_or(Error::InvalidRecord)?;
                    let data =
                        slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize);
                    Draft::decode(scope, data)
                })
                .collect()
        };
        CredFree(ptr.cast());
        result
    }
}

fn random() -> Result<Zeroizing<[u8; 80]>, Error> {
    let mut random = Zeroizing::new([0; 80]);
    // SAFETY: the system RNG fills exactly the provided writable array
    if unsafe {
        BCryptGenRandom(
            null_mut(),
            random.as_mut_ptr(),
            random.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    } < 0
    {
        return Err(Error::Unavailable);
    }
    Ok(random)
}

fn save(draft: &Draft) -> Result<(), Error> {
    let scope = &draft.scope_id;
    let mut data = draft.encode()?;
    if data.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
        return Err(Error::Limit);
    }
    let mut target = wide(&format!("{PREFIX}{scope}"));
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        CredentialBlob: data.as_mut_ptr(),
        CredentialBlobSize: data.len() as u32,
        ..Default::default()
    };
    // SAFETY: target and blob remain valid through the synchronous write
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        return Err(Error::Unavailable);
    }
    Ok(())
}

pub(super) fn execute(request: Request<'_>) -> Result<Vec<Summary>, Error> {
    let _lock = matches!(
        request,
        Request::Create(_) | Request::CreateNew(_) | Request::Rotate(..)
    )
    .then(writer_lock)
    .transpose()?;
    let now = UNIX_EPOCH
        .elapsed()
        .map_err(|_| Error::Unavailable)?
        .as_secs();
    super::record::resolve(request, read_all()?, random, now, save)
}
