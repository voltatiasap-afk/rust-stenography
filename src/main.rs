use bmp::{Image, Pixel, open};
use colored::Colorize;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    match args[1].as_str() {
        "encode" => {
            let path = &args[2];
            let message = if args.len() > 3 {
                &args[3]
            } else {
                "hello, world!"
            };
            let mut img = Image::new(256, 256);

            for (x, y) in img.coordinates() {
                img.set_pixel(
                    x,
                    y,
                    Pixel {
                        r: x as u8,
                        g: y as u8,
                        b: 128 as u8,
                    },
                );
            }

            let _ = encode(&mut img, message.as_bytes());
            img.save(&path).expect("couldnt save image");
            println!("Encoded \"{}\" in {}", message.blue(), path.yellow())
        }

        "decode" => {
            let path = &args[2];
            let mut img = open(&path).expect("could not open file");
            println!("Decoded message:\n{}", decode(&mut img).blue())
        }
        "img_decode" => {
            let double = open(&args[2]).unwrap();

            let decoded = decode_image(double);

            decoded.save("decoded_image.bmp").unwrap();
        }
        "merge" => {
            let image_1 = &args[2];
            let image_2 = &args[3];
            let img_1 = sanitize(open(&image_1).expect("could not open file"));
            let img_2 = open(&image_2).expect("could not open file");

            // let mut img_1 = Image::new(200, 200);
            // let mut img_2 = Image::new(200, 200);

            // for (x, y) in img_1.coordinates() {
            //     img_1.set_pixel(x, y, Pixel { r: 100, g: 0, b: 0 });
            // }
            //
            // for (x, y) in img_2.coordinates() {
            //     img_2.set_pixel(x, y, Pixel { r: 100, g: 0, b: 0 });
            // }

            match encode_image(img_1, img_2) {
                Ok(image) => image.save("output.bmp").unwrap(),
                Err(error) => panic!("couldnt save output: {:?}", error),
            };
        }

        _ => {
            println!("invalid action");
        }
    }
}

fn encode(img: &mut Image, bytes: &[u8]) {
    let mut curr_byte_i: usize = 0;
    let mut curr_bit_pos = 0;

    for (x, y) in img.coordinates() {
        if curr_byte_i >= bytes.len() {
            break;
        }

        let bit = (bytes[curr_byte_i] >> curr_bit_pos) & 1;

        if bit == 1 {
            img.set_pixel(
                x,
                y,
                Pixel {
                    r: x as u8,
                    g: y as u8,
                    b: 129,
                },
            );
        } else {
            img.set_pixel(
                x,
                y,
                Pixel {
                    r: x as u8,
                    g: y as u8,
                    b: 127,
                },
            );
        }

        curr_bit_pos += 1;

        if curr_bit_pos >= 8 {
            curr_byte_i += 1;
            curr_bit_pos = 0;
        }
    }
}

fn decode(img: &mut Image) -> String {
    let mut bits = Vec::new();

    for (x, y) in img.coordinates() {
        if img.get_pixel(x, y).b == 128 {
            break;
        } else {
            if img.get_pixel(x, y).b == 129 {
                bits.push(1)
            } else if img.get_pixel(x, y).b == 127 {
                bits.push(0)
            }
        }
    }

    bits.reverse();

    let mut bytes: Vec<u8> = bits
        .chunks_exact(8)
        .map(|chunk| chunk.iter().fold(0u8, |acc, &bit| (acc << 1) | bit))
        .collect();
    bytes.reverse();

    let message = String::from_utf8(bytes.clone()).expect("error decoding");

    return message;
}

fn sanitize(img: Image) -> Image {
    let mut output = Image::new(img.get_width(), img.get_height());

    for (x, y) in img.coordinates() {
        let mut red = img.get_pixel(x, y).r;
        let mut green = img.get_pixel(x, y).g;
        let mut blue = img.get_pixel(x, y).b;

        red &= 0xF0;
        green &= 0xF0;
        blue &= 0xF0;

        output.set_pixel(
            x,
            y,
            Pixel {
                r: red,
                g: green,
                b: blue,
            },
        );
    }

    output
}

fn encode_image(image_1: Image, image_2: Image) -> Result<Image, String> {
    let mut resized_img_2 = image_2.clone();

    if image_1.get_width() != image_2.get_width() || image_1.get_height() != image_2.get_height() {
        resized_img_2 = resize_image(&image_2, image_1.get_width(), image_1.get_height()).unwrap();
        let warning = "Second image got resized due to different resolutions";
        println!("{}", warning.yellow().italic());
    }
    let mut output: Image = Image::new(image_1.get_width(), image_1.get_height());

    for (x, y) in resized_img_2.coordinates() {
        let high_r = (resized_img_2.get_pixel(x, y).r & 0xF0) >> 4;
        let high_g = (resized_img_2.get_pixel(x, y).g & 0xF0) >> 4;
        let high_b = (resized_img_2.get_pixel(x, y).b & 0xF0) >> 4;

        let target_r = (image_1.get_pixel(x, y).r) | high_r;
        let target_g = (image_1.get_pixel(x, y).g) | high_g;
        let target_b = (image_1.get_pixel(x, y).b) | high_b;

        output.set_pixel(
            x,
            y,
            Pixel {
                r: target_r,
                g: target_g,
                b: target_b,
            },
        );
    }

    Ok(output)
}
fn decode_image(image: Image) -> Image {
    let mut output: Image = Image::new(image.get_width(), image.get_height());

    for (x, y) in image.coordinates() {
        let target_r = (image.get_pixel(x, y).r & 0x0F) << 4;
        let target_g = (image.get_pixel(x, y).g & 0x0F) << 4;
        let target_b = (image.get_pixel(x, y).b & 0x0F) << 4;

        output.set_pixel(
            x,
            y,
            Pixel {
                r: target_r,
                g: target_g,
                b: target_b,
            },
        );
    }
    output
}

fn resize_image(img: &Image, target_width: u32, target_height: u32) -> Result<Image, String> {
    let mut output = Image::new(target_width, target_height);

    let src_w = img.get_width();
    let src_h = img.get_height();

    for (x, y) in output.coordinates() {
        let src_x = (x as f32 * src_w as f32 / target_width as f32) as u32;
        let src_y = (y as f32 * src_h as f32 / target_height as f32) as u32;

        let pixel = img.get_pixel(
            src_x.min(src_w.saturating_sub(1)),
            src_y.min(src_h.saturating_sub(1)),
        );
        output.set_pixel(x, y, pixel);
    }

    Ok(output)
}
