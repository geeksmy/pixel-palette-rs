fn main() {
    let src = std::env::args().nth(1).unwrap();
    let dst = std::env::args().nth(2).unwrap();
    let img = image::open(&src).expect("open");
    let rgba = img.to_rgba8();
    rgba.save(&dst).expect("save");
    println!("{} -> {} ({}x{})", src, dst, rgba.width(), rgba.height());
}
