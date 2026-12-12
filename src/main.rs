fn main() {
    let kor_file = std::fs::read("./sample/kor.ttf"); // freesentation-regular.ttf
    if let Ok(size) = kor_file {
        println!("{:?}byte", size.len());
    }

    let eng_file = std::fs::read("./sample/eng.ttf"); // IosevkaTermNerdFont-regular.ttf
    if let Ok(size) = eng_file {
        println!("{:?}byte", size.len());
    }
}
