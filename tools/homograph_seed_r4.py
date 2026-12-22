"""Author-written frames for the round-4 words that the free text pool holds rarely (computing, film and shop vocabulary) and for
sentence-initial imperatives, which part-of-speech taggers miss. Every frame and filler below is written for this file.
usage: homograph_seed_r4.py OUT.jsonl   -> {"s","a","b","row","init"} for tools/train_homograph3.py --seeds
"""
import json, os, random, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
# verb: objects that go with it (used in the verb frames); the noun frames need no object
OBJ = {
    "update": ["the calendar", "your profile", "the price list", "these records", "the website", "our plans", "the software", "the map"],
    "upgrade": ["the old router", "your account", "the engine", "our tickets", "the lighting", "their equipment", "the system"],
    "remake": ["the classic movie", "that song", "the first scene", "the curtains", "the old series"],
    "reset": ["the clock", "the counter", "the alarm", "your watch", "the system", "the scoreboard", "the timer"],
    "refill": ["the bottle", "my glass", "the water tank", "your prescription", "the salt shaker", "the pen"],
    "replay": ["the video", "the last round", "the message", "that scene", "the tape"],
    "rerun": ["the program", "the race", "the analysis", "the first heat", "the experiment"],
    "retake": ["the photo", "the driving test", "the city", "the course", "the picture"],
    "rewrite": ["the ending", "the first chapter", "the code", "that letter", "the rules", "the song"],
    "reprint": ["the article", "the tickets", "the book", "the label", "the leaflet"],
    "rebound": [], "recall": ["the faulty cars", "the ambassador", "the exact date", "her face", "the first line", "the product"],
    "transfer": ["the file", "the patient", "these files to a disk", "your call", "the prisoner", "the balance", "the ownership"],
    "survey": ["the coastline", "two hundred voters", "the crowd", "the field", "the residents", "the wreckage"],
    "address": ["the letter", "the main problem", "the audience", "her concerns", "the envelope", "the committee", "the shortage"],
    "digest": ["the food", "the report", "the bad news", "raw meat", "these figures", "milk"],
    "torment": ["your sister", "the prisoners", "his little brother", "the poor cat", "us with questions"],
    "offset": ["the cost", "the losses", "the extra weight", "the tax", "the damage"],
    "overlap": ["the edges", "the two strips", "the tiles", "the boards"],
    "surcharge": ["late customers", "every passenger", "heavy parcels"],
    "imprint": ["the seal", "the date", "the pattern on the clay", "the name"],
    "mismatch": ["the socks", "the colors", "the parts"],
    "misprint": ["the date", "her name", "the title", "the address"],
    "combat": ["crime", "the fever", "poverty", "the smell", "corruption"],
    "annex": ["the province", "the valley", "the neighboring town", "the border region"],
    "refund": ["the deposit", "the ticket", "the customers", "the full amount"],
    "permit": ["the parade", "such behavior", "smoking on board", "any delay"],
    "export": ["the file", "the photos", "wheat", "the table"], "import": ["the photos", "your contacts", "tea", "the old data"],
    "uplift": ["the poor", "our spirits", "the whole town"], "traverse": ["the desert", "the ridge", "the river", "the frozen lake"],
    "dictate": ["a letter", "the terms", "the message", "the price"], "excise": ["the tumor", "the last paragraph", "the damaged tissue"],
}
N_FRAMES = ["The {w} was a disaster.", "Their {w} came as a surprise.", "Is there a new {w} yet?", "We are waiting for the {w}.", "That {w} cost us a lot of money.",
            "It was the third {w} this year.", "Nobody noticed the {w}.", "She asked about the {w}.", "After the {w}, everything changed.", "This {w} is much better.",
            "I was not happy with the {w}.", "A quick {w} would help.", "The next {w} is due in March.", "He showed me his {w}.", "The {w} has already started.",
            "The first {w} was free.", "You will get a {w} by email.", "What a terrible {w}!", "Without a {w}, we cannot go on.", "The {w} and the bill arrived together."]
NS_FRAMES = ["The {w} were a disaster.", "Both {w} came as a surprise.", "Are there any new {w}?", "We get free {w} for a year.", "Those {w} cost a lot of money.", "All {w} are listed here.",
             "Nobody noticed the {w}.", "She asked about the {w}.", "He hates {w}.", "Two {w} are planned for the summer.", "These {w} are much better.", "I have seen enough {w}.",
             "Several {w} followed.", "The first {w} were free.", "Most {w} happen at night."]
V_FRAMES = ["Please {w} {o} before you leave.", "Can you {w} {o}?", "They had to {w} {o} twice.", "I will {w} {o} tomorrow.", "We could {w} {o} together.", "Did you {w} {o}?", "She wants to {w} {o}.",
            "You must {w} {o} first.", "It is time to {w} {o}.", "He tried to {w} {o} but failed.", "Let us {w} {o} now.", "Why did they {w} {o}?", "I might {w} {o} later.", "We never {w} {o} on Sundays.",
            "How do I {w} {o}?", "They {w} {o} every autumn."]
VI_FRAMES = ["{W} {o}.", "{W} {o} now, please.", "{W} {o} and call me back.", "{W} {o} once a week.", "{W} {o} before it is too late."]
VS_FRAMES = ["She {w} {o} every day.", "He {w} {o} without asking.", "It {w} {o} on its own.", "The new boss {w} {o} once a week.", "This tool {w} {o} for you.", "Nobody {w} {o} like he does.", "The machine {w} {o} at midnight.",
             "Who {w} {o}?", "My brother often {w} {o}.", "If she {w} {o}, we are safe."]
BARE_V = {"rebound": ["The ball will rebound off the wall.", "Sales should rebound in the spring.", "The market could rebound quickly.", "We expect tourism to rebound.", "Shares rebound after every crash.", "Oil prices did not rebound."],
          "rebounds": ["The ball rebounds off the post.", "If demand rebounds, we will hire again.", "The market always rebounds.", "Trade rebounds when the strike ends.", "He shoots, misses, and the ball rebounds to him."],
          "overflow": ["The river may overflow after the storm.", "Do not let the bath overflow.", "The drains overflow every winter.", "The bins overflow by Friday."],
          "overflows": ["The gutter overflows when it rains.", "If the tank overflows, close the valve.", "The river overflows its banks.", "My inbox overflows with junk."],
          "overlap": ["The two circles overlap.", "Our holidays overlap this year.", "Their duties often overlap.", "The petals overlap slightly."],
          "overlaps": ["The meeting overlaps with lunch.", "One roof tile overlaps the next.", "Her field overlaps with mine.", "The second scene overlaps the first."]}
BARE_N = {"rebound": ["He grabbed the rebound under the basket.", "The rebound in sales was brief.", "She met him on the rebound.", "A strong rebound is expected.", "The economy saw a rebound."],
          "rebounds": ["He had twelve rebounds in the game.", "She leads the league in rebounds.", "Ten points and nine rebounds is a good night.", "Rebounds win games."]}

# readings of -s forms and rare verbs with fewer than about 25 agreed pool sentences
MORE = {
    ("addicts", "verb"): ["This game addicts children within days.", "Nicotine addicts smokers quickly.", "The app addicts its users on purpose.", "Sugar addicts some people.", "The drug addicts anyone who tries it.", "It addicts you before you notice."],
    ("affix", "noun"): ["The affix changes the meaning of the word.", "Is this affix a prefix or a suffix?", "Every affix in the list is short.", "The word has no affix.", "An affix is added to the stem.", "The second affix marks the plural.", "Find the affix in each verb."],
    ("allies", "verb"): ["She allies herself with the winners.", "The party allies itself with the unions.", "He never allies himself with cowards.", "This treaty allies the two kingdoms.", "The firm allies itself with bigger partners.", "Whoever allies himself with them will regret it.", "The duke allies his house to the crown."],
    ("combines", "noun"): ["The combines rolled across the field.", "Three combines stood in the barn.", "Farmers rent combines in August.", "New combines are very expensive.", "The combines worked through the night.", "He repairs combines and tractors.", "Both combines broke down."],
    ("defects", "verb"): ["The pilot defects to the other side.", "If one player defects, both lose.", "In the film a colonel defects with his wife.", "A diplomat defects every few years.", "She defects during the tour.", "When a member defects, the party panics.", "He defects at the border.", "Nobody defects without a reason."],
    ("discounts", "verb"): ["She discounts every rumor she hears.", "The shop discounts old stock in January.", "He discounts my advice.", "The report discounts the danger.", "This model discounts future income.", "The judge discounts his story.", "Nobody discounts her talent."],
    ("implants", "verb"): ["The surgeon implants a small device.", "He implants doubt in every mind.", "The embryo implants in the wall of the womb.", "The doctor implants the lens in minutes.", "She implants the chip under the skin.", "The team implants an electrode."],
    ("imprints", "verb"): ["The duckling imprints on its mother.", "The press imprints the logo.", "The machine imprints a date on each egg.", "A gosling imprints within hours.", "The scene imprints itself on the mind.", "He imprints his name on the wax."],
    ("ferments", "verb"): ["The dough ferments overnight.", "The juice ferments in barrels.", "Milk ferments in the heat.", "The mash ferments for a week.", "Yeast ferments the sugar.", "Anger ferments in the crowd."],
    ("recess", "verb"): ["The court will recess for lunch.", "We will recess until two o'clock.", "The committee voted to recess.", "They recess the shelves into the wall.", "The builders had to recess the lights.", "Congress will recess in August.", "Shall we recess for ten minutes?", "The jury asked to recess early."],
    ("refunds", "verb"): ["The airline refunds the full fare.", "The shop refunds you in cash.", "He refunds every late order.", "The app refunds the fee at once.", "Our store refunds broken items.", "She refunds the money herself."],
    ("transplants", "verb"): ["She transplants the roses in spring.", "The gardener transplants the young trees.", "The surgeon transplants the kidney.", "He transplants the shoots by hand.", "The novel transplants the myth to Texas.", "The team transplants tissue from the leg."],
    ("resumes", "noun"): ["Send your resumes to the front desk.", "The manager read forty resumes.", "Most resumes are too long.", "Their resumes look the same.", "We keep all resumes for a year.", "Two resumes stood out.", "The resumes are on my desk.", "She helps people with their resumes.", "Bad resumes end up in the bin."],
    ("rejects", "noun"): ["The rejects are sold at half price.", "They were all school rejects.", "The box of rejects is under the table.", "Factory rejects cost less.", "We throw the rejects away.", "A band of rejects won the cup."],
    ("upsets", "noun"): ["There were several upsets in the first round.", "The upsets shocked the fans.", "It was a day of upsets.", "Big upsets are rare in chess.", "Two upsets in one night is a record.", "Stomach upsets are common on trips."],
    ("overflows", "noun"): ["The overflows are blocked with leaves.", "Both overflows lead to the sea.", "Sewer overflows closed the beach.", "The dam has two overflows.", "Tank overflows must be reported."],
    ("escorts", "verb"): ["The guard escorts visitors to the gate.", "He escorts her home every night.", "A police car escorts the truck.", "She escorts the children across the road.", "The usher escorts you to your seat."],
    ("reruns", "verb"): ["The script reruns the job each hour.", "The channel reruns old comedies.", "She reruns the numbers.", "He reruns the scene in his head."],
    ("reruns", "noun"): ["I only watch reruns.", "The reruns are on channel four."],
}


def third(w):
    return w + ("es" if w.endswith(("ss", "sh", "ch", "x")) else "s")


def main():
    table = [l.rstrip("\n").split("\t") for l in open(os.path.join(HERE, "..", "data", "en_homograph.tsv"), encoding="utf8") if l.strip() and l[0] != "#"]
    row = {(w, r): i for i, (w, r, *_x) in enumerate(table)}
    rnd = random.Random(4); out = []

    def add(s, w, reading):
        if (w, reading) not in row:
            return
        m = re.search(r"(?<![A-Za-z'])" + w + r"(?![A-Za-z'])", s, re.I)
        a = len(s[: m.start()].encode("utf8"))
        out.append({"s": s, "a": a, "b": a + len(w), "row": row[(w, reading)], "init": m.start() == 0})
    fill = lambda f, w, o="": re.sub(r"\b([Aa]) (?=" + w + r"\b)", r"\1n " if w[0] in "aeiou" else r"\1 ", f.format(w=w, W=w.capitalize(), o=o))
    for w, objs in OBJ.items():
        ws = third(w)
        if w not in ("combat", "export", "import", "permit", "refund", "uplift", "excise", "dictate", "traverse", "address"):   # their nouns are frequent in the pool or do not fit the frames
            for f in N_FRAMES:
                add(fill(f, w), w, "noun")
            for f in NS_FRAMES:
                add(fill(f, ws), ws, "noun")
        if objs:
            for f in V_FRAMES:
                add(fill(f, w, rnd.choice(objs)), w, "verb")
            for f in VI_FRAMES * 2:
                add(fill(f, w, rnd.choice(objs)), w, "verb")
            for f in VS_FRAMES:
                add(fill(f, ws, rnd.choice(objs)), ws, "verb")
    for d, r in ((BARE_V, "verb"), (BARE_N, "noun")):
        for w, ss in d.items():
            for s in ss:
                add(s, w, r)
    for (w, r), ss in MORE.items():
        for s in ss:
            add(s, w, r)
    seen, uniq = set(), []
    for o in out:
        if (o["s"], o["a"]) not in seen:
            seen.add((o["s"], o["a"])); uniq.append(o)
    with open(sys.argv[1], "w", encoding="utf8") as f:
        for o in uniq:
            f.write(json.dumps(o, ensure_ascii=False) + "\n")
    print(len(uniq), "seeds")


main()
