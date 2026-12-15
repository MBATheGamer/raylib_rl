/// Hash functionality
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum Hash {
  /// CRC32 hash
  CRC32,

  /// MD5 hash
  MD5,

  /// SHA1 hash
  SHA1,

  /// SHA256 hash
  SHA256,
}

impl Hash {
  /// Compute hash code
  pub fn compute(&self, data: &[u8]) -> Vec<u32> {
    match self {
      // Compute CRC32 hash code, returns static int
      Hash::CRC32 => vec![unsafe { crate::ffi::ComputeCRC32(data.as_ptr(), data.len() as i32) }],
      // Compute MD5 hash code, returns static int[4] (16 bytes)
      Hash::MD5 => {
        let ptr = unsafe { crate::ffi::ComputeMD5(data.as_ptr(), data.len() as i32) };

        return unsafe { Vec::from_raw_parts(ptr, 4, 4) };
      }
      // Compute SHA1 hash code, returns static int[5] (20 bytes)
      Hash::SHA1 => {
        let ptr = unsafe { crate::ffi::ComputeSHA1(data.as_ptr(), data.len() as i32) };

        return unsafe { Vec::from_raw_parts(ptr, 5, 5) };
      }
      // Compute SHA256 hash code, returns static int[8] (32 bytes)
      Hash::SHA256 => {
        let ptr = unsafe { crate::ffi::ComputeSHA256(data.as_ptr(), data.len() as i32) };

        return unsafe { Vec::from_raw_parts(ptr, 8, 8) };
      }
    }
  }
}
