use read_fonts::{FontRef, TableProvider};

fn main() {
    /*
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
    */

    // 폰트 path를 변수에 저장
    let kor_path = "./sample/kor.ttf"; // freesentation-regular.ttf
    let eng_path = "./sample/eng.ttf"; // IosevkaTermNerdFont-regular.ttf

    // 폰트 파일을 바이트 덩어리로 읽어 들인다
    let kor_bytes = std::fs::read(kor_path).expect("파일 읽기 실패");
    let eng_bytes = std::fs::read(eng_path).expect("파일 읽기 실패");

    // 바이트 덩어리를 "폰트"로 해석.
    let kor_font = FontRef::new(&kor_bytes).expect("폰트 해석 실패");
    let eng_font = FontRef::new(&eng_bytes).expect("폰트 해석 실패");

    // maxp 표를 꺼낸다. (글리프 개수 같은 최댓값 정보가 들어 있음)
    let kor_maxp = kor_font.maxp().expect("maxp표 없음");
    let eng_maxp = eng_font.maxp().expect("maxp표 없음");

    // maxp표에서 글리프 개수를 꺼내 출력
    println!("한글 글리프 개수: {}", kor_maxp.num_glyphs());
    println!("영문 글리프 개수: {}", eng_maxp.num_glyphs());

    // unitsPerEm 출력
    let kor_head = kor_font.head().expect("head 테이블 읽기 실패");
    let eng_head = eng_font.head().expect("head 테이블 읽기 실패");
    println!("한글 units Per Em: {}", kor_head.units_per_em());
    println!("영문 units Per Em: {}", eng_head.units_per_em());
}
