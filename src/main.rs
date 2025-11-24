mod sys;
use image::ImageDecoder;

use ash::vk;
use clap::Parser;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the input file
    #[arg(short, long)]
    input: String,
}
fn main() {
    let mut texture: *mut sys::KtxTexture2 = std::ptr::null_mut();
    let args = Args::parse();

    let input_path = std::path::Path::new(&args.input);

    let decoder = image::ImageReader::open(args.input)
        .unwrap()
        .into_decoder()
        .unwrap();

    let format = match decoder.color_type() {
        image::ColorType::L8 => vk::Format::R8_UNORM,
        image::ColorType::La8 => vk::Format::R8G8_UNORM,
        image::ColorType::Rgb8 => vk::Format::R8G8B8_UNORM,
        image::ColorType::Rgba8 => vk::Format::R8G8B8A8_UNORM,
        image::ColorType::L16 => todo!(),
        image::ColorType::La16 => todo!(),
        image::ColorType::Rgb16 => todo!(),
        image::ColorType::Rgba16 => todo!(),
        image::ColorType::Rgb32F => todo!(),
        image::ColorType::Rgba32F => todo!(),
        _ => todo!(),
    };

    let create_info = sys::KtxTextureCreateInfo {
        gl_internalformat: 0,
        vk_format: format.as_raw() as u32,
        p_dfd: std::ptr::null_mut(),
        base_width: decoder.dimensions().0,
        base_height: decoder.dimensions().1,
        base_depth: 1,
        num_dimensions: 2,
        num_levels: 1,
        num_layers: 1,
        num_faces: 1,
        is_array: false,
        generate_mipmaps: false,
    };

    sys::KtxTexture2::new(&create_info, sys::KtxTextureCreateStorageEnum::AllocStorage);
}
