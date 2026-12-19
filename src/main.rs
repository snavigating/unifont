// use std::char;
// use read_fonts::types::GlyphId16;

use read_fonts::tables::glyf::Glyph;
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

    // cmap 표 (글자 -> 글리프 번호 변환 표)
    let kor_cmap = kor_font.cmap().expect("cmap 표 없음");
    let eng_cmap = eng_font.cmap().expect("cmap 표 없음");

    // hmtx표를 꺼내 (글리프별 폭 정보)
    let kor_hmtx = kor_font.hmtx().expect("hmtx 표 없음");
    let eng_hmtx = eng_font.hmtx().expect("hmtx 표 없음");

    // 글자 -> 글피프 번호 찾기 (한글-가, 영문-A)
    let kor_ga_gid = kor_cmap.map_codepoint('가').expect("가 글리프 없음");
    let eng_a_gid = eng_cmap.map_codepoint('A').expect("A 글리프 없음");

    // 글리프 번호로 폭을 찾음
    let kor_width = kor_hmtx.advance(kor_ga_gid).expect("폭 정보 없음");
    let eng_width = eng_hmtx.advance(eng_a_gid).expect("폭 정보 없음");

    println!("가의 글리프 번호: {}, 폭: {}", kor_ga_gid, kor_width);
    println!("A의 글리프 번호: {}, 폭: {}", eng_a_gid, eng_width);

    // chars 폭 확인
    let chars = [
        ("한글", '가'),
        ("한글", '나'),
        ("한글", '이'),
        ("한글", 'A'),
        ("한글", 'i'),
        ("한글", '1'),
        ("영문", 'A'),
        ("영문", 'i'),
        ("영문", 'W'),
        ("영문", '1'),
    ];

    for &(kind, char) in &chars {
        match kind {
            "한글" => match kor_cmap.map_codepoint(char) {
                Some(gid) => match kor_hmtx.advance(gid) {
                    Some(width) => println!("한글 {}의 글리프 번호: {}, 폭: {}", char, gid, width),
                    None => println!("한글 {}의 글리프 번호: {}의 폭정보 없음", char, gid),
                },
                None => println!("한글 {}의 글리프 정보 없음", char),
            },
            "영문" => match eng_cmap.map_codepoint(char) {
                Some(gid) => match eng_hmtx.advance(gid) {
                    Some(width) => println!("영문 {}의 글리프 번호: {}, 폭: {}", char, gid, width),
                    None => println!("영문 {}의 글리프 번호: {}의 폭정보 없음", char, gid),
                },
                None => println!("영문 {}의 글리프 정보 없음", char),
            },
            _ => {}
        }
    }

    // 완성형 한글의 글자수 확인
    let mut count: u32 = 0;
    for code in 0xAC00u32..=0xD7A3u32 {
        // 숫자를 글자(char)로 바꿔요. 실패할 수 있어서 Option이 들어와요
        if let Some(ch) = char::from_u32(code) {
            // cmap에 이 글자가 있으면 count를 1 올려요.
            if kor_cmap.map_codepoint(ch).is_some() {
                count += 1;
            }
        }
    }
    println!("지원하는 한글 완성형: {}자", count);

    // 폰트 안에 어떤 표들이 있는지 태그(이름표)를 모두 출력해요
    // table_directory.table_records()가 표 목록을 돌려줌
    for record in kor_font.table_directory.table_records() {
        // tag()는 표 이름이고, 4글자짜리 이름표예요 (예: glyf, cmap)
        println!("한글 폰트 저장 표: {}", record.tag());
    }

    for record in eng_font.table_directory.table_records() {
        // tag()는 표 이름이고, 4글자짜리 이름표예요 (예: glyf, cmap)
        println!("영문 폰트 저장 표: {}", record.tag());
    }

    // 한글 글자의 윤곽선 확인하기
    // loca (위치표)와 glyf(모양표) 꺼내기
    let kor_loca = kor_font.loca(None).expect("한글 loca 표 없음");
    let kor_glyf = kor_font.glyf().expect("한글 glyf 표 없음");

    // '가'의 글리프 번호를 cmap으로 찾음
    let kor_ga_gid = kor_cmap.map_codepoint('가').expect("한글 가 글리프 없음");

    // loca로 위치를 찾아 glyf에서 글리프를 꺼냄 (빈 글리프면 None)
    match kor_loca
        .get_glyf(kor_ga_gid, &kor_glyf)
        .expect("한글 글리프 읽기 실패")
    {
        // 단순 글리프: 윤곽선(contour)의 개수를 출력
        Some(Glyph::Simple(g)) => {
            println!("한글 단순 글리프, 윤곽선 {} 개", g.number_of_contours())
        }
        // 합성 글리프: 다른 글리프를 이어 붙인 것
        Some(Glyph::Composite(_)) => println!("한글 합성 글리프"),
        // 모양이 없는 글리프 (예: 공백)
        None => println!("한글 빈 글리프"),
    }

    // 영문 글자의 윤곽선 확인하기
    // loca (위치표)와 glyf(모양표) 꺼내기
    let eng_loca = eng_font.loca(None).expect("영문 loca 표 없음");
    let eng_glyf = eng_font.glyf().expect("영문 glyf 표 없음");

    // '가'의 글리프 번호를 cmap으로 찾음
    let eng_a_gid = eng_cmap.map_codepoint('A').expect("한글 A 글리프 없음");

    // loca로 위치를 찾아 glyf에서 글리프를 꺼냄 (빈 글리프면 None)
    match eng_loca
        .get_glyf(eng_a_gid, &eng_glyf)
        .expect("영문 글리프 읽기 실패")
    {
        // 단순 글리프: 윤곽선(contour)의 개수를 출력
        Some(Glyph::Simple(g)) => {
            println!("영문 단순 글리프, 윤곽선 {} 개", g.number_of_contours())
        }
        // 합성 글리프: 다른 글리프를 이어 붙인 것
        Some(Glyph::Composite(_)) => println!("영문 합성 글리프"),
        // 모양이 없는 글리프 (예: 공백)
        None => println!("영문 빈 글리프"),
    }

    // 글리프 종류별 개수 세기
    let (mut simple, mut composite, mut empty) = (0, 0, 0);

    for code in 0xAC00u32..=0xD7A3u32 {
        // 숫자를 글자로 바꾸고, cmap에서 글리프 번호 찾기 (실패시 건너뛰기)
        let Some(ch) = char::from_u32(code) else {
            continue;
        };
        let Some(gid) = kor_cmap.map_codepoint(ch) else {
            continue;
        };

        // 글리프를 꺼내서 종류별로 카운트한다
        match kor_loca.get_glyf(gid, &kor_glyf).expect("글리프 읽기 실패") {
            Some(Glyph::Simple(_)) => simple += 1,
            Some(Glyph::Composite(_)) => composite += 1,
            None => empty += 1,
        }
    }
    println!("단순 {} / 합성 {} / 빈 글리프 {}", simple, composite, empty);

    // 영문 폰트의 cmap에 등록된 모든 (글자번호, 글리프 번호) 쌍을 돌면서
    // 글자번호 구간별로 몇 개인지 세어 봐요
    // let (mut basic, mut pua, mut supp_pua, mut other) = (0, 0, 0, 0);

    // iter() 지원 안함 -> 한글의 codepoint로 순회
    // for (code, _gid) in eng_cmap.iter() {
    //     match code {
    //         0x0000..=0xDFFF => basic += 1,     //일반 글자 영역
    //         0xE000..=0xF8FF => pua += 1,       // 사용자영역 (아이콘 다수)
    //         0xF000..=0x10FFF => supp_pua += 1, // 보조 사용자 영역 (Material 아이콘 등)
    //         _ => other += 1,                   // 그 밖의 영역
    //     }
    // }

    // println!(
    //     "영문- 일반 {} / 사용자 영역 {} / 보조영역 {} / 기타 {}",
    //     basic, pua, supp_pua, other
    // );

    let basic = count_range(&eng_cmap, 0x0000, 0xD7FF);
    let pua = count_range(&eng_cmap, 0xE000, 0xF8FF);
    let supp_pua = count_range(&eng_cmap, 0xF900, 0xEFFFF);
    let other = count_range(&eng_cmap, 0xF0000, 0x10FFFF);
    let total = basic + pua + supp_pua + other;
    println!(
        "영문- 일반 {} / 사용자 영역 {} / 보조영역 {} / 기타 {} : 합계 {}",
        basic, pua, supp_pua, other, total
    );
}

fn count_range(cmap: &read_fonts::tables::cmap::Cmap, start: u32, end: u32) -> usize {
    // start부터 end까지 (끝 포함) 번호를 하나씩 확인
    (start..=end)
        // 번호를 글자로 바꿔요 (잘못된 번호는 건너뛰어요)
        .filter_map(char::from_u32)
        // cmap에 글리프가 있는 글자만 남겨요
        .filter(|&ch| cmap.map_codepoint(ch).is_some())
        // 남은 개수를 세요
        .count()
}
