// unifont: 1~3단계 정리 (폰트 읽기 -> 분석 -> 글리프 번호 대응표)
use read_fonts::tables::cmap::Cmap;
use read_fonts::tables::glyf::Glyph;
use read_fonts::{FontRef, TableProvider};
use std::collections::{BTreeSet, HashMap, HashSet};
// unifont: 4단계
use write_fonts::from_obj::ToOwnedTable; // .to_owned_table() 기능 가져오기
use write_fonts::tables::glyf::CompositeGlyph;
use write_fonts::tables::glyf::Glyph as WriteGlyph;
use write_fonts::tables::glyf::SimpleGlyph; // 내가 소유하는 '단순 글리프' 타입 // 쓰기용 Glyph에 별명 붙임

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

    // '한'의 글리프가 단순 글리프이면 src라는 이름으로 꺼내요
    let han = kor_cmap.map_codepoint('한').unwrap();
    if let Some(Glyph::Simple(src)) = loca.get_glyf(han, &glyf).expect("글리프 읽기 실패") {
        let copy: SimpleGlyph = src.to_owned_table(); // 빌려 보던 것을 내 사본으로 만들기
        println!("복사한 '한'의 윤곽선: {}개", copy.contours.len()); // 윤곽선(닫힌 선) 개수 출력
    } // copy는 여기까지만 살아 있어요

    let mut kor_glyphs: Vec<SimpleGlyph> = Vec::new(); // 복사본을 담을 빈 목록
    for &old in &kor_keep {
        // 옛 번호를 작은 것부터 하나씩 꺼냄
        // u32를 GlyphId 번호 타입으로 바꿔요
        let gid = read_fonts::types::GlyphId::new(old);
        if let Some(Glyph::Simple(src)) = loca.get_glyf(gid, &glyf).expect("글리프 읽기 실패")
        {
            kor_glyphs.push(src.to_owned_table()); // 사본을 만들어 맨뒤에 추가
        }
    }
    println!("담은 한글 글리프: {}개", kor_glyphs.len());
    // println!("새로운 한글 글리프 0번: {:?}", kor_glyphs[0]);

    // 영문 glyphs 번호 넣기
    // - 공백(space)은 모양 없지만, 자리는 차지해야 함
    // - Some은 글리프가 있음, None은 모양이 없는 공백
    let shapes = [Some("A"), None, Some("B")];
    let mut list: Vec<&str> = Vec::new(); // 결과를 담을 빈 목록
    for shape in shapes {
        match shape {
            Some(s) => list.push(s), // 있으면 그대로 담기
            // None => {}               // 없으면 아무것도 안함 (문제가 있는 부분)
            None => list.push(" "),
        }
    }
    println!("{:?}", list); // 결과 확인

    // glyphs를 담을 빈 목록
    // WriteGlyph : Empth(빈 글리프), Simple(단순), Composite(합성)
    // let mut glyphs: Vec<WriteGlyph> = Vec::new();
    // glyphs.push(WriteGlyph::Empty); // 0번자리: Empty 글리프
    // glyphs.push(WriteGlyph::Simple(kor_glyphs[0].clone())); // 1번자리: 첫 한글의 사본
    // glyphs.push(WriteGlyph::Simple(kor_glyphs[1].clone())); // 2번자리: 첫 한글의 사본
    // println!("담은 글리프: {}", glyphs.len()); // 개수 출력

    // 영문 글리프 종류 수
    // 영문 글리프 위치표
    let eng_loca = eng.loca(None).expect("loca 없음");
    // 영문 글리프 모양표
    let eng_glyf = eng.glyf().expect("glyf 없음");
    let (mut s, mut c, mut e) = (0, 0, 0); // 단순, 합성, 빈 개수
    for &old in &eng_keep {
        // 남길 영문 글리프를 하나씩
        let gid = read_fonts::types::GlyphId::new(old); // 번호 타입으로 변경
        match eng_loca.get_glyf(gid, &eng_glyf).expect("글리프 읽기 실패") {
            Some(Glyph::Simple(_)) => s += 1,
            Some(Glyph::Composite(_)) => c += 1,
            None => e += 1,
        }
    }
    println!("영문 단순 {} / 합성 {} / 빈 {}", s, c, e);

    // 영문 합성 글리프 목록 확인
    let mut missing: BTreeSet<u32> = BTreeSet::new(); // 빠진 부품 번호 (중복 제거)
    for &old in &eng_keep {
        // 남길 영문 글리프 하나씩 확인
        let gid = read_fonts::types::GlyphId::new(old); // 번호 타입으로 변경
        if let Some(Glyph::Composite(comp)) =
            eng_loca.get_glyf(gid, &eng_glyf).expect("글리프 읽기 실패")
        {
            for part in comp.components() {
                // 이 글리프가 쓰는 부품들
                let part_id = part.glyph.to_u32(); // 부품의 옛 번호
                if !eng_keep.contains(&part_id) {
                    // 남길 목록에 없으면
                    missing.insert(part_id); // 빠진 부품 기록
                }
            }
        }
    }
    println!("빠진 부품 글리프: {}개", missing.len());

    // 미싱한 번호에 대해 재 점검
    let mut keep = BTreeSet::from([1, 2]);
    let mut missing = BTreeSet::from([5, 7]);
    loop {
        // 반복 확인
        if missing.is_empty() {
            break;
        }
        keep.extend(missing.iter());
        missing = BTreeSet::new();
    }
    println!("{:?}", keep); //결과 확인
    println!("{:?}", missing);

    // missing된 글리프 추가하고 재 확인하기
    // 영문 keep 글리프를 변경가능하게 바꿈
    let mut eng_keep: BTreeSet<u32> = eng_keep.into_iter().collect();
    // let mut eng_keep: BTreeSet<u32> = eng_set.into_iter().collect();
    // 영문 위치표
    let eng_loca = eng.loca(None).expect("loca 없음");
    // 영문 모양표
    let eng_glyf = eng.glyf().expect("glyf 없음");
    // 빠진 글리프가 없을때까지 확인
    loop {
        let mut missing: BTreeSet<u32> = BTreeSet::new(); // 빠진 글리프 담을 변수
        for &old in &eng_keep {
            // 남길 글리프 하나씩 확인
            let gid = read_fonts::types::GlyphId::new(old);
            if let Some(Glyph::Composite(comp)) =
                eng_loca.get_glyf(gid, &eng_glyf).expect("글리프 읽기 싪패")
            {
                for part in comp.components() {
                    let part_id = part.glyph.to_u32();
                    if !eng_keep.contains(&part_id) {
                        missing.insert(part_id);
                    }
                }
            }
        }
        if missing.is_empty() {
            break;
        }
        println!("부품 {}개 추가", missing.len());
        eng_keep.extend(missing.iter());
    }

    // 새로운 한글 영문 글리프 개수
    println!(
        "한글 글리프 개수: {}, 영문 글리프 개수: {}",
        kor_keep.len(),
        eng_keep.len()
    );
    // eng_map와 kor_map 업데이트
    let eng_map = make_map(&eng_keep, 0);
    let kor_map = make_map(&kor_keep, eng_keep.len() as u32); // 영문 뒤에 이어 붙임
    println!("한글 시작번호: {:?}", kor_map.values().min());

    //     for &old in &eng_keep {
    //         let gid = read_fonts::types::GlyphId::new(old);
    //         if let Some(Glyph::Composite(src)) =
    //             eng_loca.get_glyf(gid, &eng_glyf).expect("글리프 읽기 실패")
    //         {
    //             let mut copy: CompositeGlyph = src.to_owned_table();
    //
    //             for part in copy.components_mut() {
    //                 let before = part.glyph.to_u32();
    //                 let new = eng_map[&before];
    //                 part.glyph = read_fonts::types::GlyphId::new(new);
    //                 println!("{} -> {}", before, new);
    //             }
    //         }
    //     }

    // 새 번호 순서대로 담을 목록
    let mut glyphs: Vec<WriteGlyph> = Vec::new();
    for &old in &eng_keep {
        let gid = read_fonts::types::GlyphId::new(old);
        match eng_loca.get_glyf(gid, &eng_glyf).expect("글리프 읽기 실패") {
            None => glyphs.push(WriteGlyph::Empty),
            Some(Glyph::Simple(src)) => glyphs.push(WriteGlyph::Simple(src.to_owned_table())),
            Some(Glyph::Composite(src)) => {
                let mut copy: CompositeGlyph = src.to_owned_table();
                for part in copy.components_mut() {
                    let before = part.glyph.to_u32();
                    let new = eng_map[&before];
                    part.glyph = read_fonts::types::GlyphId::new(new);
                    // println!("{} - {}", before, new);
                }
                glyphs.push(WriteGlyph::Composite(copy));
            }
        }
    }
    println!("영문 {}개", glyphs.len());

    // 한글이어서 담기
    for &old in &kor_keep {
        let gid = read_fonts::types::GlyphId::new(old);
        match loca.get_glyf(gid, &glyf).expect("글리프 읽기 실패") {
            Some(Glyph::Simple(src)) => glyphs.push(WriteGlyph::Simple(src.to_owned_table())),
            _ => panic!("{} 번은 단순 글리프가 아니에요", old),
        }
    }

    println!("전체 {}개", glyphs.len());

    // loca, glyf를 만들기 위한 표를 만드는 도구
    let mut builder = write_fonts::tables::glyf::GlyfLocaBuilder::new();

    for glyph in &glyphs {
        // 모양표, 위치표 추가
        builder.add_glyph(glyph).expect("글리프 추가 실패");
    }

    let (new_glyf, new_loca, loca_format) = builder.build();
    println!("loca 형식: {:?}", loca_format);

    let mut metrics: Vec<write_fonts::tables::hmtx::LongMetric> = Vec::new(); // 폭 정보 목록
    for (keep, hmtx) in [(&eng_keep, &eng_hmtx), (&kor_keep, &kor_hmtx)] {
        // 영문 먼저, 그다음 한글
        for &old in keep {
            // 옛 번호를 작은 것부터
            let gid = read_fonts::types::GlyphId::new(old); // 번호 타입으로 변환
            let advance = hmtx.advance(gid).expect("폭 없음"); // 원래 폭 (한글은 751 그대로)
            let side_bearing = hmtx.side_bearing(gid).expect("왼쪽 여백 없음"); // 원래 여백
            metrics.push(write_fonts::tables::hmtx::LongMetric {
                advance,
                side_bearing,
            }); // 담기
        }
    }
    println!("폭 정보 {}개", metrics.len()); // 개수 확인

    // 생선한 metrix로 신규 hmtx표 생성
    let new_hmtx = write_fonts::tables::hmtx::Hmtx::new(metrics, Vec::new()); // 폭 목록으로 hmtx 표 만들기
    println!("hmtx 항목: {}", new_hmtx.h_metrics.len());
    // println!("{}", metrics.len()); // metrics 데이터가 무브됨

    // cmap table을 담을 목록
    let mut mappings = Vec::new();
    // 모든 유니코드 글자를 하나씩
    for ch in (0..=0x10FFFF).filter_map(char::from_u32) {
        // 한글 완성형이면 한글 폰트에서
        let new = if HANGUL.contains(&(ch as u32)) {
            // 옛 번호를 새번호로
            kor_cmap.map_codepoint(ch).map(|old| kor_map[&old.to_u32()])
        } else {
            // 나머지는 영문 폰트에서 옛 번호를 새 번호로
            eng_cmap.map_codepoint(ch).map(|old| eng_map[&old.to_u32()])
        };

        // 글리프가 있는 글자만
        if let Some(pair) = new {
            // 짝으로 담기
            mappings.push((ch, read_fonts::types::GlyphId::new(pair)));
        }
    }
    println!("cmap에 담을 글자: {}", mappings.len());
    let new_cmap =
        write_fonts::tables::cmap::Cmap::from_mappings(mappings).expect("cmap 만들기 실패");

    // 영문 maxp 사본 생성
    let mut new_maxp: write_fonts::tables::maxp::Maxp =
        eng.maxp().expect("maxp 없음").to_owned_table();
    println!("고치기 전: {}", new_maxp.num_glyphs); // 원래 글리프 수
    new_maxp.num_glyphs = glyphs.len() as u16; // 글리프 수 바꾸기
    println!("고친 후: {}", new_maxp.num_glyphs); // 바꾼 글리프 수 확인

    // 영문 hhea의 사본
    let mut new_hhea: write_fonts::tables::hhea::Hhea =
        eng.hhea().expect("hhea 없음").to_owned_table();

    // hmtx에 담은 폭 항목 수
    new_hhea.number_of_h_metrics = glyphs.len() as u16;
    println!("hhea 폭 항목 수: {}", new_hhea.number_of_h_metrics); // 확인
    // 영문 폰트의 원래 최댓값
    println!("가장 넓은 폭: {:?}", new_hhea.advance_width_max);

    // 영문 head의 사본
    let mut new_head: write_fonts::tables::head::Head =
        eng.head().expect("head 없음").to_owned_table();

    // Short는 0, Long은 1로 적어요
    new_head.index_to_loc_format = loca_format as i16;
    println!("loca 형식 번호: {}", new_head.index_to_loc_format); // 확인

    // 새로운 폰트 표를 새이름으로 저장하기
    let kor_maxp = kor.maxp().expect("maxp 없음"); // 한글 maxp 읽기
    new_maxp.max_points = new_maxp.max_points.max(kor_maxp.max_points()); // 점 개수는 더 큰 쪽
    new_maxp.max_contours = new_maxp.max_contours.max(kor_maxp.max_contours()); // 윤곽선 수도 더 큰 쪽

    // 이름 변경
    let mut new_name: write_fonts::tables::name::Name =
        eng.name().expect("name 없음").to_owned_table(); // 이름표 사본
    new_name.name_record = new_name
        .name_record
        .into_iter()
        .map(|mut record| {
            // 이름 항목을 하나씩 고쳐요
            let id = record.name_id.to_u16(); // 항목 종류 번호
            if id == 1 || id == 4 || id == 16 {
                // 글꼴 이름을 적는 항목들
                record.string = String::from("MyMergedMono").into(); // 새 이름
            }
            if id == 6 {
                // 공백 없이 적는 내부 이름
                record.string = String::from("MyMergedMono-Regular").into();
            }
            record // 고친(또는 그대로인) 항목을 돌려줘요
        })
        .collect(); // 다시 모으기

    let mut font = write_fonts::FontBuilder::new(); // 빈 서류철
    font.add_table(&new_glyf).expect("glyf 실패"); // 새로 만든 표들 끼우기
    font.add_table(&new_loca).expect("loca 실패");
    font.add_table(&new_hmtx).expect("hmtx 실패");
    font.add_table(&new_cmap).expect("cmap 실패");
    font.add_table(&new_maxp).expect("maxp 실패");
    font.add_table(&new_hhea).expect("hhea 실패");
    font.add_table(&new_head).expect("head 실패");
    font.add_table(&new_name).expect("name 실패");

    for name in [b"OS/2", b"cvt ", b"fpgm", b"prep", b"gasp"] {
        // 영문 것을 그대로 쓸 표 ("cvt "는 공백 포함)
        let tag = read_fonts::types::Tag::new(name); // 표 이름표
        if let Some(data) = eng.table_data(tag) {
            // 표가 있으면
            font.add_raw(tag, data.as_bytes()); // 내용 그대로 끼우기
        }
    }

    let post_tag = read_fonts::types::Tag::new(b"post"); // post 표 이름표
    let mut post = eng.table_data(post_tag).expect("post 없음").as_bytes()[..32].to_vec(); // 앞 32바이트만 복사
    post[..4].copy_from_slice(&[0, 3, 0, 0]); // 버전 3.0: 글리프 이름 목록 없음
    font.add_raw(post_tag, post); // 끼우기

    std::fs::write("./merged.ttf", font.build()).expect("저장 실패"); // 묶어서 파일로 저장
    println!("저장 완료: merged.ttf"); // 확인

    // 겹치는 아이콘 확인
    for ch in ['※', '♡', '♪'] {
        // 확인할 기호를 하나씩
        match eng_cmap.map_codepoint(ch) {
            // 영문 폰트에 있는지 찾기
            Some(gid) => println!("{} 영문 폭: {:?}", ch, eng_hmtx.advance(gid)), // 있으면 폭 출력
            None => println!("{} 영문 폰트에 없음", ch), // 없으면 알려 주기
        }
    }
}
