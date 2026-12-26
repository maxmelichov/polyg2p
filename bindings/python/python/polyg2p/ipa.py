"""The IPA inventory: symbols for any language, a tokenizer, a normaliser and a folding to the espeak vocabulary.

    >>> from polyg2p import ipa_tokenize, ipa_normalize, ipa_to_espeak_vocab
    >>> ipa_normalize("t'a:")
    'tʼaː'
    >>> ipa_tokenize("ˈt͡ʃʰãːⁿda˥")
    [('ˈ', 'stress'), ('t͡ʃʰ', 'segment'), ('ãː', 'segment'), ('ⁿd', 'segment'), ('a', 'segment'), ('˥', 'tone')]
    >>> ipa_to_espeak_vocab("t͡ʃʰãːⁿda˥")
    'ʧʰãːnda˥'

The work is done in Rust (src/ipa.rs); docs/ipa.md describes the symbol set.
"""

from __future__ import annotations

from typing import NamedTuple, Optional

from . import _polyg2p as _core


class IpaSymbol(NamedTuple):
    id: int  # stable; 0 pad, 1 unknown, 2 begin, 3 end are not symbols
    symbol: str
    kind: str
    description: str
    status: str  # current, obsolete, extIPA, VoQS, non-IPA
    canonical: str  # what ipa_normalize writes for it
    in_espeak_vocab: bool
    espeak: str  # what ipa_to_espeak_vocab writes for it, "" when it is dropped
    name: str  # Unicode name


def ipa_symbols() -> list[IpaSymbol]:
    """Every atomic symbol, in id order."""
    return [IpaSymbol(*row) for row in _core.ipa_symbols()]


def ipa_tokenize(text: str) -> list[tuple[str, str]]:
    """``(token, kind)`` pairs; kind is segment, tone, stress, boundary, punctuation, stray or unknown.
    The tokens joined are ``text``."""
    return _core.ipa_tokenize(text)


def ipa_normalize(text: str) -> str:
    """Canonical spelling (NFD): look-alikes, typewriter forms, withdrawn letters and ligatures replaced."""
    return _core.ipa_normalize(text)


def ipa_to_espeak_vocab(text: str) -> str:
    """The nearest string inside the usual espeak vocabulary (``VOCAB``)."""
    return _core.ipa_to_espeak_vocab(text)


_RAW_ESPEAK = str.maketrans({"ʧ": "tʃ", "ʤ": "dʒ", "ʦ": "ts", "ʣ": "dz"})


def ipa_to_raw_espeak(text: str) -> str:
    """The affricates in two symbols (``tʃ``), as espeak-ng itself writes them, for a voice trained on its raw output."""
    # (the mark that keeps Polish trz apart from cz is polyg2p's own)
    return text.replace("t̺ʃ", "tʃ").replace("d̺ʒ", "dʒ").translate(_RAW_ESPEAK)


def ipa_unknown(text: str) -> list[tuple[str, Optional[str]]]:
    """Characters outside the inventory, each with the symbol probably meant (or None)."""
    return _core.ipa_unknown(text)


def ipa_parse(phone: str) -> tuple[str, str]:
    """``(class, description)`` of one phone; raises ValueError when it is not one."""
    return _core.ipa_parse(phone)


def ipa_encode(text: str) -> list[int]:
    """Ids of the characters of ``ipa_normalize(text)``, 1 for unknown ones."""
    return _core.ipa_encode(text)


def ipa_decode(ids: list[int]) -> str:
    """The string of a list of ids; ids that are no symbol are left out."""
    return _core.ipa_decode(ids)
