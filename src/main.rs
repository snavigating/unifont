fn main() {
    // 폰트 array: (이름, 경로)
    let fonts = [
        ("한글", "./sample/kor.ttf"), // freesentation-regular.ttf
        ("영문", "./sample/eng.ttf"), // IosevkaTermNerdFont-regular.ttf
    ];

    // fonts를 꺼내서 처리
    for (name, path) in fonts {
        match std::fs::read(path) {
            // 폰트 이름과 크기 출력
            Ok(bytes) => println!("{} 폰트: {:.1} KB", name, bytes.len() as f64 / 1024.0),
            Err(e) => println!("{} 폰트 읽기 실패: {}", name, e),
        }
    }
}
