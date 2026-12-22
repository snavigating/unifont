// unifont: 1~3단계 정리 (폰트 읽기 -> 분석 -> 글리프 번호 대응표)
use read_fonts::tables::cmap::Cmap;
use read_fonts::tables::glyf::Glyph;
use read_fonts::{FontRef, TableProvider};
use std::collections::{BTreeSet, HashMap, HashSet};
// unifont: 4단계
use write_fonts::from_obj::ToOwnedTable; // .to_owned_table() 기능 가져오기
use write_fonts::tables::glyf::SimpleGlyph; // 내가 소유하는 '단순 글리프' 타입

const KOR_PATH: &str = "./sample/kor.ttf"; // Freesentation-Regular.ttf
const ENG_PATH: &str = "./sample/eng.ttf"; // IosevkaTermNerdFont-Regular.ttf

// 한글 완성형 범위 (가 ~ 힣)
const HANGUL: std::ops::RangeInclusive<u32> = 0xAC00..=0xD7A3;

// 파일을 읽어 바이트 덩어리로 돌려줘요
fn load(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{} 읽기 실패: {}", path, e))
}

// 범위 안에서 cmap에 글리프가 있는 글자 수를 세요
fn count_range(cmap: &Cmap, start: u32, end: u32) -> usize {
    (start..=end)
        .filter_map(char::from_u32) // 서로게이트(D800~DFFF)는 건너뜀
        .filter(|&ch| cmap.map_codepoint(ch).is_some())
        .count()
}

// 범위 안의 글자들이 가리키는 글리프 번호를 집합에 모아요 (중복 제거)
fn collect_gids(cmap: &Cmap, start: u32, end: u32, set: &mut HashSet<u32>) {
    for ch in (start..=end).filter_map(char::from_u32) {
        if let Some(gid) = cmap.map_codepoint(ch) {
            set.insert(gid.to_u32());
        }
    }
}

// 남길 옛 번호(오름차순) -> 새 번호 대응표. start는 새 번호의 시작값
fn make_map(keep: &BTreeSet<u32>, start: u32) -> HashMap<u32, u32> {
    keep.iter()
        .enumerate()
        .map(|(i, &old)| (old, start + i as u32))
        .collect()
}

fn main() {
    let kor_bytes = load(KOR_PATH);
    let eng_bytes = load(ENG_PATH);
    let kor = FontRef::new(&kor_bytes).expect("한글 폰트 해석 실패");
    let eng = FontRef::new(&eng_bytes).expect("영문 폰트 해석 실패");

    // ---- 1단계: 기본 정보 ----
    println!(
        "글리프 수: 한글 {} / 영문 {}",
        kor.maxp().unwrap().num_glyphs(),
        eng.maxp().unwrap().num_glyphs()
    );
    println!(
        "unitsPerEm: 한글 {} / 영문 {}",
        kor.head().unwrap().units_per_em(),
        eng.head().unwrap().units_per_em()
    );

    for (name, font) in [("한글", &kor), ("영문", &eng)] {
        let tags: Vec<String> = font
            .table_directory
            .table_records()
            .iter()
            .map(|r| r.tag().to_string())
            .collect();
        println!("{} 표 목록: {}", name, tags.join(", "));
    }

    let kor_cmap = kor.cmap().expect("cmap 없음");
    let eng_cmap = eng.cmap().expect("cmap 없음");

    // ---- 2단계: 폭 확인 (cmap -> hmtx) ----
    let eng_hmtx = eng.hmtx().unwrap();
    let kor_hmtx = kor.hmtx().unwrap();
    let a = eng_cmap.map_codepoint('A').unwrap();
    let ga = kor_cmap.map_codepoint('가').unwrap();
    println!(
        "영문 A 폭 {:?} / 한글 가 폭 {:?}",
        eng_hmtx.advance(a),
        kor_hmtx.advance(ga)
    );

    println!(
        "한글 폰트의 완성형: {}자",
        count_range(&kor_cmap, *HANGUL.start(), *HANGUL.end())
    );
    println!(
        "영문 폰트의 완성형(충돌): {}자",
        count_range(&eng_cmap, *HANGUL.start(), *HANGUL.end())
    );

    // 한글 글리프 종류 (단순/합성/빈)
    let loca = kor.loca(None).expect("loca 없음");
    let glyf = kor.glyf().expect("glyf 없음");
    let (mut simple, mut composite, mut empty) = (0, 0, 0);
    for ch in HANGUL.filter_map(char::from_u32) {
        let Some(gid) = kor_cmap.map_codepoint(ch) else {
            continue;
        };
        match loca.get_glyf(gid, &glyf).expect("글리프 읽기 실패") {
            Some(Glyph::Simple(_)) => simple += 1,
            Some(Glyph::Composite(_)) => composite += 1,
            None => empty += 1,
        }
    }
    println!("한글 단순 {} / 합성 {} / 빈 {}", simple, composite, empty);

    // ---- 3단계: 남길 글리프 모으기 ----
    // 영문: 구간별로 나눠 하나의 집합에 모아요 (서로게이트 구간 제외)
    let mut eng_set: HashSet<u32> = HashSet::new();
    for (s, e) in [
        (0x0000, 0xD7FF),
        (0xE000, 0xF8FF),
        (0xF900, 0xEFFFF),
        (0xF0000, 0x10FFFF),
    ] {
        collect_gids(&eng_cmap, s, e, &mut eng_set);
    }
    eng_set.insert(0); // .notdef는 항상 남겨요

    // 한글: 완성형 11,172자
    let mut kor_set: HashSet<u32> = HashSet::new();
    collect_gids(&kor_cmap, *HANGUL.start(), *HANGUL.end(), &mut kor_set);

    // 정렬된 집합(BTreeSet)으로 바꿔 새 번호를 매겨요
    let eng_keep: BTreeSet<u32> = eng_set.into_iter().collect();
    let kor_keep: BTreeSet<u32> = kor_set.into_iter().collect();
    let eng_map = make_map(&eng_keep, 0);
    let kor_map = make_map(&kor_keep, eng_keep.len() as u32); // 영문 뒤에 이어 붙임

    println!(
        "영문 대응표 {} / 한글 대응표 {}",
        eng_map.len(),
        kor_map.len()
    );
    println!("영문 .notdef 새 번호: {:?}", eng_map.get(&0));
    println!("총 글리프: {} (한도 65535)", eng_map.len() + kor_map.len());

    // unifont 4단계
    // '가'의 글리프가 단순 글리프이면 src라는 이름으로 꺼내요
    if let Some(Glyph::Simple(src)) = loca.get_glyf(ga, &glyf).expect("글리프 읽기 실패") {
        let copy: SimpleGlyph = src.to_owned_table(); // 빌려 보던 것을 내 사본으로 만들기
        println!("복사한 '가'의 윤곽선: {}개", copy.contours.len()); // 윤곽선(닫힌 선) 개수 출력
    } // copy는 여기까지만 살아 있어요
}
