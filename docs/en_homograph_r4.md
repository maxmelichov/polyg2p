# English heteronym model, round 4: noun / verb stress pairs

This is about an optional model file with share-alike training text, which is not in the Python wheel. The model in the wheel
([sources](en_homograph_licence_notes.txt), [results](results/en.md)) is trained without that text and decides all 120 words below: 96 in its
first network, 24 in an add-on made with the same `tools/homograph_addon.py`. Compared on 2026-12-22:

- `tests/en_homograph_dev3.tsv`, the selection set of round 4: the model in the wheel reads 179 of 201 sentences, round 4 read 95.5%. Most of
  its misses are a bare verb after a noun ("Chile exports copper", "The page updates by itself").
- Four words take a fixed reading from the words before them, ahead of the model (`fixed_reading` in `src/en.rs`): *live* (long live, went
  live), *wound* (to wound, would not wound), *read* (had better read, is better read) and *supplements* (takes supplements). Every other
  decision is the model's.

Add-on: `train_homograph_clean.py POOL POS SENSE --pool-words --frames FRAMES --d 16 --hidden 64 --buckets 8192 --steps 3000 --seed-share 0.4`,
then `homograph_addon.py BASE bag3.pt OUT --d 16 --hidden 64 --buckets 8192`.

The rest of this page is the report of round 4.

Round 3 decides 162 words. Words such as survey, update, transfer or address were not among them and kept one dictionary stress in
every sentence. Round 4 appends 120 words (240 readings) to `data/en_homograph.tsv`: ten base words a check on 120 author-written sentences named, the -s forms
of the pairs that were already there, and further pairs. A pair was taken when CMUdict lists more than one stress or Webster 1913 (public
domain) gives the noun and the verb a different one, for the word or its base form, and both readings are in normal US use (proceeds,
discourse, rebound and replay rest on usage alone); words where the choice is only a matter of accent
(finance, research, adult, detail) were left out, as were pairs whose rarer reading the free text pool holds almost never and whose
dictionary reading is already the common one.

**The first network is untouched.** `en_homograph.g2p` now holds two networks: the round-3 one, byte for byte, and a small add-on (bag3,
d 32, 32,768 buckets, hidden 128, int8) that decides only the appended words (`addon` in the header, see `src/homograph.rs`). Every decision
for the 162 earlier words is therefore the same as before. One network retrained on everything was also measured: equal on average, but it
changed about 0.8% of the decisions for the earlier words, in both directions.

Training: `tools/homograph_pool.py --words` over the round-3 text sources, labels from two part-of-speech taggers that must agree
(`tools/homograph_tag_label.py`; on hand-tagged sentences the agreed labels were right 1,021 of 1,021 times), slot silver
(`tools/homograph_silver2.py --round4`), author-written frames (`tools/homograph_seed_r4.py`), then `tools/train_homograph3.py` with the
round-3 data beside it and `tools/homograph_addon.py`. Every input went through `tools/homograph_leakcheck.py`.

    train_homograph3.py CORPUS/data --arch bag3 --d 32 --buckets 32768 --hidden 128 --mode full --seed 1 --steps 11000 \
        --gold-share 0.10 --pool-share 0.72 --seed-share 0.25 --silver ... --seeds ... --pool ... --out DIR
    homograph_addon.py ROUND3.g2p DIR/bag3_full.pt en_homograph.g2p --d 32 --hidden 128 --buckets 32768

File: sha256 `f706435d777d41854630937346c237f0a09362a08fc5316bd812925066491664`, 8.3 MB.

| | round 3 | round 4 |
|---|---|---|
| 120 author-written stress-pair sentences (dev: their misses named ten of the added words) | 106 | 115 |
| `tests/en_homograph_dev3.tsv` (201, selection set, new words) | 48.5% | 95.5% |
| UD English-EWT, new words (211, selection set) | 53.1% | 97.2% |
| Wikipedia Homograph eval, micro / macro | 96.1 / 96.2 | 96.1 / 96.2 |
| `tests/en_homograph_cases.tsv` / `cases2` | 92.3 / 91.4 | 92.3 / 91.4 |

Known limits: a bare verb after a noun subject with nothing else to show it is one ("Chile exports copper", "Metal contracts in the cold") is
still often read as a noun, and the earlier words keep their round-3 errors.
