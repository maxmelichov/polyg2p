"""Ancient Greek (`grc`): what the spelling cannot decide.

The Greek alphabet has one letter each for short and long α ι υ. The gold takes the length from the dictionary (its
headwords have no macrons), so length is not scored on a i y; it stays scored on ɛː ɔː eː uː, which are written.
"""
PAIRS = [(v + "\u030c\u02d0", v + "\u0301") for v in "aiy"] + [(v + "\u0302\u02d0", v + "\u0302") for v in "aiy"]
PAIRS += [(v + "\u0301\u02d0", v + "\u0301") for v in "aiy"] + [(v + "\u02d0", v) for v in "aiy"]
