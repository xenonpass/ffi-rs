use crate::error::ButaneError;
use crate::ffi;

// argon2id params for key derivation
#[derive(Debug, Clone, Copy)]
pub struct Argon2Params {
    pub t_cost: u32,
    pub m_cost: u32,
    pub parallelism: u32,
}

impl Argon2Params {
    // returns the engine's default argon2id parameters
    pub fn defaults() -> Result<Self, ButaneError> {
        let mut raw = std::mem::MaybeUninit::<ffi::butane_argon2id_params>::zeroed();
        // raw is a valid, aligned pointer to stack alloced memory
        let code = unsafe { ffi::butane_argon2id_default_params(raw.as_mut_ptr()) };
        ButaneError::from_code(code)?;
        // if butane_argon2id_default_params returns OK, then the struct is fully initialized
        let raw = unsafe { raw.assume_init() };
        Ok(Self {
            t_cost: raw.t_cost,
            m_cost: raw.m_cost,
            parallelism: raw.parallelism,
        })
    }

    // convert to c struct
    fn to_raw(self) -> ffi::butane_argon2id_params {
        ffi::butane_argon2id_params {
            t_cost: self.t_cost,
            m_cost: self.m_cost,
            parallelism: self.parallelism,
            tag_length: ffi::BUTANE_KEY_SIZE as u32,
        }
    }
}

// holds [ciphertext, nonce, tag] from a single encryption
#[derive(Debug, Clone)]
pub struct EncryptedData {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub tag: [u8; ffi::BUTANE_TAG_SIZE],
}

// aes or xchacha
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CipherMode {
    Aes256Gcm,
    XChaCha20Poly1305,
}

// safe handle
pub struct Butane {
    ctx: ffi::butane_t,
    mode: CipherMode,
}

// sends data across threads
unsafe impl Send for Butane {}
// syncs internally
unsafe impl Sync for Butane {}

impl Butane {
    // derive a key from password + salt and return context
    pub fn new(password: &str, salt: &[u8], params: Argon2Params) -> Result<Self, ButaneError> {
        // butane_init allocs a new context, returns null when fail
        let ctx = unsafe { ffi::butane_init() };
        if ctx.is_null() {
            return Err(ButaneError::InitFailed);
        }

        let raw_params = params.to_raw();

        // ctx is non-null and valid, password/salt point to valid slices
        let code = unsafe {
            ffi::butane_derive_key(
                ctx,
                password.as_ptr(),
                password.len(),
                salt.as_ptr(),
                salt.len(),
                &raw_params,
            )
        };

        if let Err(e) = ButaneError::from_code(code) {
            // if ctx is non-null and was successfully allocated above
            unsafe { ffi::butane_free(ctx) };
            return Err(e);
        }

        // if ctx is non-null and initialized
        let mode_id = unsafe { ffi::butane_get_cipher_mode(ctx) };
        let mode = match mode_id {
            ffi::BUTANE_CIPHER_AES256GCM => CipherMode::Aes256Gcm,
            ffi::BUTANE_CIPHER_XCHACHA20 => CipherMode::XChaCha20Poly1305,
            _ => {
                // if ctx is non-null
                unsafe { ffi::butane_free(ctx) };
                return Err(ButaneError::InvalidParam);
            }
        };

        Ok(Self { ctx, mode })
    }

    pub fn cipher_mode(&self) -> CipherMode {
        self.mode
    }

    fn nonce_size(&self) -> usize {
        match self.mode {
            CipherMode::Aes256Gcm => ffi::BUTANE_AES_GCM_NONCE_SIZE,
            CipherMode::XChaCha20Poly1305 => ffi::BUTANE_XCHACHA_NONCE_SIZE,
        }
    }

    // returns [ciphertext, nonce, tag]
    pub fn encrypt(&self, data: &[u8]) -> Result<EncryptedData, ButaneError> {
        let mut ciphertext = vec![0u8; data.len()];
        let mut nonce = vec![0u8; ffi::BUTANE_MAX_NONCE_SIZE];
        let mut tag = [0u8; ffi::BUTANE_TAG_SIZE];

        // if ctx is valid for the lifetime of self, all buffers are correctly sized
        let code = unsafe {
            ffi::butane_encrypt(
                self.ctx,
                data.as_ptr(),
                data.len(),
                ciphertext.as_mut_ptr(),
                nonce.as_mut_ptr(),
                tag.as_mut_ptr(),
            )
        };
        ButaneError::from_code(code)?;

        // trim nonce to actual cipher mode size
        nonce.truncate(self.nonce_size());

        Ok(EncryptedData {
            ciphertext,
            nonce,
            tag,
        })
    }

    // if everything is valid, return plaintext
    pub fn decrypt(
        &self,
        ciphertext: &[u8],
        nonce: &[u8],
        tag: &[u8],
    ) -> Result<Vec<u8>, ButaneError> {
        if tag.len() != ffi::BUTANE_TAG_SIZE {
            return Err(ButaneError::InvalidParam);
        }

        let expected_nonce = self.nonce_size();
        if nonce.len() != expected_nonce {
            return Err(ButaneError::InvalidParam);
        }

        let mut plaintext = vec![0u8; ciphertext.len()];

        // if ctx is valid, all slice pointers are valid and correctly sized
        let code = unsafe {
            ffi::butane_decrypt(
                self.ctx,
                ciphertext.as_ptr(),
                ciphertext.len(),
                plaintext.as_mut_ptr(),
                nonce.as_ptr(),
                tag.as_ptr(),
            )
        };
        ButaneError::from_code(code)?;

        Ok(plaintext)
    }

    // decrypt directly from EncryptedData struct
    pub fn decrypt_encrypted(&self, enc: &EncryptedData) -> Result<Vec<u8>, ButaneError> {
        self.decrypt(&enc.ciphertext, &enc.nonce, &enc.tag)
    }
}

impl Drop for Butane {
    fn drop(&mut self) {
        // if the ctx was allocated by butane_init and is not null [checked in new()]
        // butane_free internally calls butane_clean to wipe key stuff before de-alloc
        unsafe { ffi::butane_free(self.ctx) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_params() -> Argon2Params {
        Argon2Params {
            t_cost: 1,
            m_cost: 256,
            parallelism: 1,
        }
    }

    #[test]
    fn new_and_drop() {
        let salt = [0x42u8; ffi::BUTANE_SALT_SIZE];
        let ctx = Butane::new("secure-password...yes-it-is", &salt, test_params());
        assert!(ctx.is_ok());
        // drop is called automatically
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let salt = [0x42u8; ffi::BUTANE_SALT_SIZE];
        let ctx = Butane::new("secure-password...yes-it-is", &salt, test_params()).unwrap();

        let plaintext = b"hi, im the wrapper :D";
        let encrypted = ctx.encrypt(plaintext).unwrap();

        assert_eq!(encrypted.ciphertext.len(), plaintext.len());
        assert_ne!(&encrypted.ciphertext, plaintext);

        let decrypted = ctx.decrypt_encrypted(&encrypted).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn decrypt_bad_tag_fails() {
        let salt = [0x42u8; ffi::BUTANE_SALT_SIZE];
        let ctx = Butane::new("secure-password...yes-it-is", &salt, test_params()).unwrap();

        let encrypted = ctx.encrypt(b"secret").unwrap();
        let mut bad_tag = encrypted.tag;
        bad_tag[0] ^= 0xff;

        let result = ctx.decrypt(&encrypted.ciphertext, &encrypted.nonce, &bad_tag);
        assert!(result.is_err());
    }

    #[test]
    fn wrong_nonce_size_rejected() {
        let salt = [0x42u8; ffi::BUTANE_SALT_SIZE];
        let ctx = Butane::new("secure-password...yes-it-is", &salt, test_params()).unwrap();

        let result = ctx.decrypt(b"data", &[0u8; 5], &[0u8; ffi::BUTANE_TAG_SIZE]);
        assert_eq!(result, Err(ButaneError::InvalidParam));
    }

    #[test]
    fn wrong_tag_size_rejected() {
        let salt = [0x42u8; ffi::BUTANE_SALT_SIZE];
        let ctx = Butane::new("secure-password...yes-it-is", &salt, test_params()).unwrap();

        let nonce_len = ctx.nonce_size();
        let result = ctx.decrypt(b"data", &vec![0u8; nonce_len], &[0u8; 8]);
        assert_eq!(result, Err(ButaneError::InvalidParam));
    }

    #[test]
    fn cipher_mode_is_valid() {
        let salt = [0x42u8; ffi::BUTANE_SALT_SIZE];
        let ctx = Butane::new("secure-password...yes-it-is", &salt, test_params()).unwrap();
        let mode = ctx.cipher_mode();
        assert!(mode == CipherMode::Aes256Gcm || mode == CipherMode::XChaCha20Poly1305);
    }

    #[test]
    fn default_params_loads() {
        let params = Argon2Params::defaults().unwrap();
        assert!(params.t_cost > 0);
        assert!(params.m_cost > 0);
        assert!(params.parallelism > 0);
    }
}
