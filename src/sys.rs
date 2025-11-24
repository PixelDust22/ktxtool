#[repr(C)]
pub struct KtxTexture2(*mut ());
impl KtxTexture2 {
    pub fn new(
        create_info: &KtxTextureCreateInfo,
        storage_allocation: KtxTextureCreateStorageEnum,
    ) -> Self {
        unsafe extern "C" {
            fn ktxTexture2_Create(
                create_info: &KtxTextureCreateInfo,
                storage_allocation: KtxTextureCreateStorageEnum,
                texture: &mut *mut (),
            );
        }
        let mut ptr: *mut () = std::ptr::null_mut();
        unsafe {
            ktxTexture2_Create(create_info, storage_allocation, &mut ptr);
        }
        Self(ptr)
    }
}
impl Drop for KtxTexture2 {
    fn drop(&mut self) {
        unsafe extern "C" {
            fn ktxTexture2_Destroy(
                texture: *mut (),
            );
        }
        unsafe {
            ktxTexture2_Destroy(self.0);
        }
    }
}

/// Represents creation parameters for a KTX texture.
#[derive(Debug, Clone)]
#[repr(C)]
pub struct KtxTextureCreateInfo {
    /// Internal format for the texture, e.g., GL_RGB8.
    /// Ignored when creating a KtxTexture2.
    pub gl_internalformat: u32,

    /// VkFormat for texture. Ignored when creating a KtxTexture1.
    pub vk_format: u32,

    /// Pointer to DFD (Data Format Descriptor).
    /// Used only when creating a KtxTexture2 and only if vk_format is
    /// VK_FORMAT_UNDEFINED. This is typically an array of u32s.
    ///
    /// In Rust, this is a raw pointer, similar to `ktx_uint32_t*` in C.
    pub p_dfd: *mut u32,

    /// Width of the base level of the texture.
    pub base_width: u32,

    /// Height of the base level of the texture.
    pub base_height: u32,

    /// Depth of the base level of the texture.
    pub base_depth: u32,

    /// Number of dimensions in the texture, 1, 2 or 3.
    pub num_dimensions: u32,

    /// Number of mip levels in the texture. Should be 1 if `generate_mipmaps` is true.
    pub num_levels: u32,

    /// Number of array layers in the texture.
    pub num_layers: u32,

    /// Number of faces: 6 for cube maps, 1 otherwise.
    pub num_faces: u32,

    /// Set to true if the texture is to be an array texture.
    /// Means OpenGL will use a GL_TEXTURE_*_ARRAY target.
    pub is_array: bool,

    /// Set to true if mipmaps should be generated for the texture when loading
    /// into a 3D API.
    pub generate_mipmaps: bool,
}

#[repr(C)]
pub enum KtxTextureCreateStorageEnum {
    /// Don't allocate any image storage.
    NoStorage = 0,
    // AllocateImageStorage = 1
    AllocStorage = 1,
}
