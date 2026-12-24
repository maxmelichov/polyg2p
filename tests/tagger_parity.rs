//! The shared-encoder refactor of tagger.rs must not change any logit: checks a digest of the
//! committed Russian context model's outputs (compare the same test on the commit before the refactor).
use polyg2p::tagger::Tagger;

#[test]
fn digest() {
    let m = Tagger::open(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/data/ru-ctx.g2p"))).unwrap();
    let mut acc = 0u64;
    for s in ["на столе стоит замок и ёлка", "все дела идут хорошо", "она берёт всё что есть на полке"] {
        let ids = m.encode(s);
        let lg = m.forward(&ids);
        for v in lg.cons.iter().chain(&lg.vow).chain(&lg.stress) {
            acc = acc.wrapping_mul(1099511628211).wrapping_add(v.to_bits() as u64);
        }
    }
    println!("DIGEST {acc}");
    // value recorded on x86_64 for the committed ru-ctx.g2p (int8, 14M parameters, tools/train_ru.py --d 384 --layers 8); it replaced the earlier 1.5M student (9220334301654860735)
    #[cfg(not(target_arch = "aarch64"))]
    assert_eq!(acc, 5807916490573078541);
}

/// `forward_at` gives the rows of `forward` to the bit, on the shipped model of eight blocks. (Not with the
/// NEON tile, where the bits of a row depend on the rows beside it.)
#[cfg(any(not(target_arch = "aarch64"), polyg2p_portable))]
#[test]
fn some_rows_are_those_of_the_full_run() {
    let m = Tagger::open(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/data/ru-ctx.g2p"))).unwrap();
    let ids = m.encode("она берёт всё что есть на полке.");
    let l = ids.len();
    let full = m.forward(&ids);
    let third: Vec<usize> = (0..l).filter(|p| p % 3 == 1).collect();
    for keep in [vec![0], vec![l - 1], vec![0, l - 1], third, (0..l).collect()] {
        let part = m.forward_at(&ids, &keep);
        assert_eq!(part.len, keep.len());
        for (part, full) in [(&part.cons, &full.cons), (&part.vow, &full.vow), (&part.stress, &full.stress)] {
            let n = full.len() / l;
            let want = keep.iter().flat_map(|&p| &full[p * n..(p + 1) * n]).map(|v| v.to_bits());
            assert!(part.iter().map(|v| v.to_bits()).eq(want), "{keep:?}");
        }
    }
}
