use bmp::{Image, Pixel, open};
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
                        r: safe_random_color(),
                        g: safe_random_color(),
                        b: safe_random_color(),
                    },
                );
            }

            let _ = encode(&mut img, message.as_bytes());
            img.save(&path).expect("couldnt save image");
        }

        "decode" => {
            let path = &args[2];
            let mut img = open(&path).expect("could not open file");
            println!("Decoded message: {}", decode(&mut img))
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
                    r: safe_random_color(),
                    g: safe_random_color(),
                    b: 129,
                },
            );
        } else {
            img.set_pixel(
                x,
                y,
                Pixel {
                    g: safe_random_color(),
                    r: safe_random_color(),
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

fn safe_random_color() -> u8 {
    loop {
        let color: u8 = rand::random();
        if color != 127 && color != 129 {
            return color;
        }
    }
}
