// raw ffi bindings for butane

#![allow(non_camel_case_types)]

use std::os::raw::c_int;

// codes
pub const BUTANE_OK: c_int = 0;
pub const BUTANE_ERR_NOMEM: c_int = -1;
pub const BUTANE_ERR_PARAM: c_int = -2;
pub const BUTANE_ERR_MLOCK: c_int = -3;
pub const BUTANE_ERR_AUTH: c_int = -4;

// sizes
pub const BUTANE_KEY_SIZE: usize = 32;
pub const BUTANE_SALT_SIZE: usize = 16;
pub const BUTANE_TAG_SIZE: usize = 16;

// nonce sizes
pub const BUTANE_AES_GCM_NONCE_SIZE: usize = 12;
pub const BUTANE_XCHACHA_NONCE_SIZE: usize = 24;
pub const BUTANE_MAX_NONCE_SIZE: usize = 24;

// cipher mode identifiers
pub const BUTANE_CIPHER_AES256GCM: c_int = 1;
pub const BUTANE_CIPHER_XCHACHA20: c_int = 2;

// opaque context handle
#[repr(C)]
pub struct butane_ctx {
    _opaque: [u8; 0],
}

pub type butane_t = *mut butane_ctx;

// argon2id parameters
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct butane_argon2id_params {
    pub t_cost: u32,
    pub m_cost: u32,
    pub parallelism: u32,
    pub tag_length: u32,
}

unsafe extern "C" {
    // lifecycle
    pub fn butane_init() -> butane_t;
    pub fn butane_free(ctx: butane_t);
    pub fn butane_clean(ptr: *mut std::ffi::c_void, len: usize);

    // cipher query
    pub fn butane_get_cipher_mode(ctx: butane_t) -> c_int;

    // key derivation
    pub fn butane_argon2id_default_params(params: *mut butane_argon2id_params) -> c_int;

    pub fn butane_derive_key(
        ctx: butane_t,
        password: *const u8,
        password_len: usize,
        salt: *const u8,
        salt_len: usize,
        params: *const butane_argon2id_params,
    ) -> c_int;

    pub fn butane_argon2id_hash(
        out: *mut u8,
        out_len: u32,
        password: *const u8,
        password_len: usize,
        salt: *const u8,
        salt_len: usize,
        params: *const butane_argon2id_params,
    ) -> c_int;

    // authenticated encryption
    pub fn butane_encrypt(
        ctx: butane_t,
        in_: *const u8,
        in_len: usize,
        out: *mut u8,
        nonce: *mut u8,
        tag: *mut u8,
    ) -> c_int;

    pub fn butane_decrypt(
        ctx: butane_t,
        in_: *const u8,
        in_len: usize,
        out: *mut u8,
        nonce: *const u8,
        tag: *const u8,
    ) -> c_int;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_c_header() {
        assert_eq!(BUTANE_OK, 0);
        assert_eq!(BUTANE_ERR_NOMEM, -1);
        assert_eq!(BUTANE_ERR_PARAM, -2);
        assert_eq!(BUTANE_ERR_MLOCK, -3);
        assert_eq!(BUTANE_ERR_AUTH, -4);
        assert_eq!(BUTANE_KEY_SIZE, 32);
        assert_eq!(BUTANE_SALT_SIZE, 16);
        assert_eq!(BUTANE_TAG_SIZE, 16);
        assert_eq!(BUTANE_AES_GCM_NONCE_SIZE, 12);
        assert_eq!(BUTANE_XCHACHA_NONCE_SIZE, 24);
        assert_eq!(BUTANE_MAX_NONCE_SIZE, 24);
    }

    #[test]
    fn init_and_free_roundtrip() {
        unsafe {
            let ctx = butane_init();
            assert!(!ctx.is_null());

            let mode = butane_get_cipher_mode(ctx);
            assert!(mode == BUTANE_CIPHER_AES256GCM || mode == BUTANE_CIPHER_XCHACHA20);

            butane_free(ctx);
        }
    }

    #[test]
    fn derive_key_and_encrypt_decrypt() {
        unsafe {
            let ctx = butane_init();
            assert!(!ctx.is_null());

            let password = b"testing.123";
            let salt = [0x42u8; BUTANE_SALT_SIZE];

            let mut params = std::mem::zeroed::<butane_argon2id_params>();
            butane_argon2id_default_params(&mut params);
            params.t_cost = 1;
            params.m_cost = 256;
            params.parallelism = 1;

            let ret = butane_derive_key(
                ctx,
                password.as_ptr(),
                password.len(),
                salt.as_ptr(),
                salt.len(),
                &params,
            );
            assert_eq!(ret, BUTANE_OK);

            let plaintext = b"hello";
            let mut ciphertext = vec![0u8; plaintext.len()];
            let mut nonce = [0u8; BUTANE_MAX_NONCE_SIZE];
            let mut tag = [0u8; BUTANE_TAG_SIZE];

            let ret = butane_encrypt(
                ctx,
                plaintext.as_ptr(),
                plaintext.len(),
                ciphertext.as_mut_ptr(),
                nonce.as_mut_ptr(),
                tag.as_mut_ptr(),
            );
            assert_eq!(ret, BUTANE_OK);

            let mut decrypted = vec![0u8; plaintext.len()];
            let ret = butane_decrypt(
                ctx,
                ciphertext.as_ptr(),
                ciphertext.len(),
                decrypted.as_mut_ptr(),
                nonce.as_ptr(),
                tag.as_ptr(),
            );
            assert_eq!(ret, BUTANE_OK);
            assert_eq!(&decrypted, plaintext);

            butane_free(ctx);
        }
    }
}
