fn main() {
    // 사용 폰트를 array 생성
    let font_file = [
        "./sample/kor.ttf", // freesentation-regular.ttf
        "./sample/eng.ttf", // IosevkaTermNerdFont-regular.ttf
    ];

    // 에러 처리를 위해 match 문으로 변경하여 출력
    for index in 0..2 {
        let result = std::fs::read(font_file[index]);
        match result {
            Ok(bytes) => println!("{} 바이트", bytes.len()),
            Err(e) => println!("읽기 실패: {}", e),
        }
    }
}
