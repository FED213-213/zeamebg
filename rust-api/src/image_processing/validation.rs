use image::{DynamicImage, ImageDecoder, ImageReader, Limits};

use std::io::Cursor;

const MAX_IMAGE_PIXELS: u64 = 25_000_000;

pub fn decode_image(data: &[u8]) -> Result<(DynamicImage, image::ImageFormat), String> {
    if data.is_empty() {
        return Err("Please upload an image.".to_string());
    }

    let reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|_| "Invalid image format.".to_string())?;

    let format = reader.format().ok_or("Could not detect image format.")?;

    let mut decoder = reader
        .into_decoder()
        .map_err(|_| "Invalid or damaged image.".to_string())?;

    let mut limits = Limits::default();
    limits.max_image_width = Some(25_000);
    limits.max_image_height = Some(25_000);
    limits.max_alloc = Some(256 * 1024 * 1024);

    decoder
        .set_limits(limits)
        .map_err(|_| "Image exceeds allowed resource limits.".to_string())?;

    let orientation = decoder
        .orientation()
        .map_err(|_| "Could not read image orientation.".to_string())?;

    let (width, height) = decoder.dimensions();

    if width as u64 * height as u64 > MAX_IMAGE_PIXELS {
        return Err("Image dimensions are too large.".to_string());
    }

    let mut image =
        DynamicImage::from_decoder(decoder).map_err(|_| "Invalid or damaged image.".to_string())?;

    image.apply_orientation(orientation);

    let image = DynamicImage::ImageRgba8(image.to_rgba8());

    Ok((image, format))
}
