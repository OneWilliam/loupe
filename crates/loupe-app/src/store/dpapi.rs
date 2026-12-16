//! Encrypt file-backed credentials for the current Windows user.
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};

pub(super) fn protect(bytes: &[u8]) -> anyhow::Result<Vec<u8>> {
    transform(bytes, true)
}

pub(super) fn unprotect(bytes: &[u8]) -> anyhow::Result<Vec<u8>> {
    transform(bytes, false)
}

fn transform(bytes: &[u8], encrypt: bool) -> anyhow::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into()?,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    // SAFETY: DPAPI only reads the input for the duration of the call. It allocates
    // the result on success and transfers ownership to the caller via LocalFree.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(&input, null(), null(), null(), null(), flags, &mut output)
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                flags,
                &mut output,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let mut result = Vec::new();
        if output.cbData != 0 {
            result = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        }
        LocalFree(output.pbData.cast());
        Ok(result)
    }
}
