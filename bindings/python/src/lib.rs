//! Python bindings for polyg2p (the Rust core: en, es, it, de).
use std::path::PathBuf;

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;

#[pyclass(frozen, module = "polyg2p._polyg2p")]
struct Engine {
    inner: polyg2p::G2p,
}

fn lang(l: &str) -> PyResult<polyg2p::Lang> {
    polyg2p::Lang::parse(l).ok_or_else(|| PyValueError::new_err(format!("unsupported language for the Rust core: {l}")))
}

/// Japanese and Chinese without their dictionaries would come back empty: raise instead, naming the missing or bad file.
fn ready(g: &polyg2p::G2p, l: polyg2p::Lang) -> PyResult<()> {
    g.missing_data(l).map_or(Ok(()), |why| Err(PyRuntimeError::new_err(why)))
}

#[pymethods]
impl Engine {
    /// Engine(data_dir=None): data_dir holds optional en.lex / en.g2p / de.lex / it.lex ... files.
    #[new]
    #[pyo3(signature = (data_dir=None))]
    fn new(data_dir: Option<PathBuf>) -> Self {
        Engine { inner: polyg2p::G2p::new(data_dir.as_deref()) }
    }

    /// Phonemize one text. The GIL is released while Rust works.
    fn phonemize(&self, py: Python<'_>, text: &str, lang_code: &str) -> PyResult<String> {
        let l = lang(lang_code)?;
        ready(&self.inner, l)?;
        let text = text.to_owned();
        Ok(py.allow_threads(|| self.inner.phonemize(&text, l)))
    }

    /// Context readings of every polyphonic character of `text` for `zh`, `yue` or `ja`:
    /// a list of `(character index, reading)`. Empty when the model file (`zh-poly.g2p`,
    /// `yue-poly.g2p`, `ja-poly.g2p`) is not in the data directory.
    fn readings(&self, py: Python<'_>, text: &str, lang_code: &str) -> PyResult<Vec<(usize, String)>> {
        if polyg2p::polyphone::PolyLang::parse(lang_code).is_none() {
            return Err(PyValueError::new_err(format!("no polyphone model for language: {lang_code}")));
        }
        let text = text.to_owned();
        Ok(py.allow_threads(|| self.inner.readings(&text, lang_code)))
    }

    /// Chinese characters of `text` that `hak` or `cdo` has no reading for; `phonemize` leaves them out.
    fn unread(&self, text: &str, lang_code: &str) -> PyResult<String> {
        Ok(self.inner.unread(text, lang(lang_code)?).into_iter().collect())
    }

    /// Phonemize many texts in one call (cheaper per item than repeated calls).
    fn phonemize_batch(&self, py: Python<'_>, texts: Vec<String>, lang_code: &str) -> PyResult<Vec<String>> {
        let l = lang(lang_code)?;
        ready(&self.inner, l)?;
        Ok(py.allow_threads(|| self.inner.phonemize_batch(&texts, l)))
    }
}

/// Rows of the IPA inventory: (id, symbol, kind, description, status, canonical, in_espeak_vocab, espeak, unicode name).
#[pyfunction]
fn ipa_symbols() -> Vec<(u16, char, &'static str, &'static str, &'static str, &'static str, bool, &'static str, &'static str)> {
    polyg2p::ipa::symbols().iter().map(|s| (s.id, s.symbol, s.kind.name(), s.description, s.status, s.canonical, s.in_espeak_vocab, s.espeak, s.name)).collect()
}

#[pyfunction]
fn ipa_tokenize(text: &str) -> Vec<(String, &'static str)> {
    polyg2p::ipa::tokenize(text).into_iter().map(|t| (t.text.to_string(), t.kind.name())).collect()
}

#[pyfunction]
fn ipa_normalize(text: &str) -> String {
    polyg2p::ipa::normalize(text)
}

#[pyfunction]
fn ipa_to_espeak_vocab(text: &str) -> String {
    polyg2p::ipa::to_espeak_vocab(text)
}

#[pyfunction]
fn ipa_unknown(text: &str) -> Vec<(char, Option<String>)> {
    polyg2p::ipa::unknown_symbols(text)
}

/// (class, description) of one phone, or ValueError saying why it is none.
#[pyfunction]
fn ipa_parse(phone: &str) -> PyResult<(&'static str, String)> {
    polyg2p::ipa::parse(phone).map(|p| (p.class.name(), p.describe())).map_err(|e| PyValueError::new_err(format!("{phone}: {e}")))
}

#[pyfunction]
fn ipa_encode(text: &str) -> Vec<u16> {
    polyg2p::ipa::encode(text)
}

#[pyfunction]
fn ipa_decode(ids: Vec<u16>) -> String {
    polyg2p::ipa::decode(&ids)
}

#[pymodule]
fn _polyg2p(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Engine>()?;
    m.add_function(wrap_pyfunction!(ipa_symbols, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_tokenize, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_normalize, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_to_espeak_vocab, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_unknown, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_parse, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_encode, m)?)?;
    m.add_function(wrap_pyfunction!(ipa_decode, m)?)?;
    let core: Vec<&str> = polyg2p::Lang::every().into_iter().filter(|l| l.implemented()).map(|l| l.code()).collect();
    m.add("CORE_LANGS", core)?;
    m.add("HTML_NAMES", polyg2p::html_names().collect::<Vec<_>>())?;
    let all: Vec<&str> = polyg2p::Lang::every().into_iter().map(|l| l.code()).collect();
    m.add("ALL_LANGS", all)?;
    Ok(())
}
