use num::{Complex};
use std::{fs::File, str::FromStr};
use image::ColorType;
use image::png::PNGEncoder;
use std::{env, vec};

/// a mandelbrot set includes those complex numbers which when put in z*z + c equation
/// does not become monotically increasing function rather stay in a range
/// we are returning the iter index at which some complex number will go monotonically increasing
/// if it does not until the limit is reached then we can safely bet that it will not cross for 
/// greater iterations and is a mandelbrot set complex number 
fn escape_time(c: Complex<f64>, limit: usize) -> Option<usize> {
    let mut z = Complex{
        re: 0.0,
        im: 0.0
    };
    for i in 0..limit {
        if z.norm_sqr() > 4.0 {
            return Some(i);
        }
        z = z * z + c;
    }
    None
}

fn parse_pair<T: FromStr>(s: &str, sep: char) -> Option<(T,T)> {
    match s.find(sep) {
        None => None,
        Some(index) => match (T::from_str(&s[..index]), T::from_str(&s[index+1..])){
            (Ok(l_val),Ok(r_val))=> Some((l_val, r_val)),
            _ => None
        }
    }
}

fn parse_complex(s: &str) -> Option<Complex<f64>>{
    match parse_pair(s, ',') {
        Some((re, im)) => Some(Complex { re, im }),
        None => None
    }
}

fn map_pixel_to_point(bounds: (usize,usize), pixels: (usize, usize), upper_left: Complex<f64>, lower_right: Complex<f64>) -> Complex<f64> {
    let width = lower_right.re - upper_left.re;
    let height = upper_left.im - lower_right.im;
    Complex { 
        re: (upper_left.re + pixels.0 as f64 * width / bounds.0 as f64), 
        im: (upper_left.im - pixels.1 as f64 * height / bounds.1 as f64) 
    }
}

fn render(pixels: &mut [u8], bounds: (usize, usize), upper_left: Complex<f64>, lower_right: Complex<f64>){
    assert!(pixels.len() == bounds.0 * bounds.1);
    for row in 0..bounds.1 {
        for col in 0..bounds.0 {
            let point = map_pixel_to_point(bounds, (col, row), upper_left, lower_right);
            pixels[row * bounds.0 + col] = match escape_time(point, 255) {
                None => 0,
                Some(val) => 255 - val as u8
            }
        }
    }
}

fn write_image(filename: &str, pixels: &mut [u8], bounds: (usize,usize)) -> Result<(), std::io::Error> {
    let output = File::create(filename)?;
    let encoder = PNGEncoder::new(output);
    encoder.encode(&pixels, bounds.0 as u32, bounds.1 as u32, ColorType::Gray(8))?;
    Ok(())
}


#[test]
fn map_pixel_to_point_test() {
    assert_eq!(map_pixel_to_point((100,200), (25,175), Complex { re: -1.0, im: 1.0 }, Complex { re: 1.0, im: -1.0 }), Complex {re: -0.5, im: -0.75});
}

#[test]
fn parse_complex_test() {
    assert_eq!(parse_complex("10.0,-20.0"), Some(Complex {re: 10.0, im: -20.0}));
    assert_eq!(parse_complex("10.0x"), None);
}

#[test]
fn parse_pair_test() {
    assert_eq!(parse_pair::<i32>("", ','), None);
    assert_eq!(parse_pair::<i32>("10,", ','), None);
    assert_eq!(parse_pair::<i32>(",10", ','), None);
    assert_eq!(parse_pair::<i32>("10,20", ','), Some((10,20)));
    assert_eq!(parse_pair::<f64>("1.5x2.1", 'x'), Some((1.5,2.1)));

}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Usage: {} FILENAME PIXELS UPPERLEFT LOWERRIGHT", args[0]);
        eprintln!("Example: {} mandel.png 1000x750 -1.2,1.5 1.3,-1.2", args[0]);

        std::process::exit(1);
    }
    let bounds = parse_pair(&args[2], 'x').expect("error parsing image dimensions");
    let upperleft = parse_complex(&args[3]).expect("error parsing upperleft coordinate");
    let lowerright = parse_complex(&args[4]).expect("error parsing lowerright coordinate");

    let mut pixels = vec![0; bounds.0 * bounds.1];

    render(&mut pixels, bounds, upperleft, lowerright);
    write_image(&args[1], &mut pixels, bounds).expect("error writing to image");
}
