# Review batch M6-01: grammar notes

The learner note shown for every rule the engine can cite (`grammar/notes/rules.json`):
in Explain cards under "Why?", and under each Check my Greek issue.
A Rust test (`epos-ffi`, `every_rule_has_a_note`) scans the engine sources and fails if a rule has no note, or if a note's rule no longer exists.
The notes are written for Epos. Each Smyth section number was checked against the 1920 edition,
but only for its topic, so please confirm that each section is the one a learner should read.

Mark the first column of each row:

- ✓ correct and clear;
- ~ correct, but could be clearer (suggest wording);
- ✗ wrong (write the correction);
- § the Smyth reference is wrong or a better one exists.

## Greek → English

|  | rule | title | note | Smyth |
| --- | --- | --- | --- | --- |
|  | `L3.coordination` | Coordination | καί and τε join words or clauses of equal standing; τε … καί and καί … καί mean 'both … and'. Each conjunct is translated in the same role and joined with 'and'. | 2164, 2868 |
|  | `L4.sense.composed` | Meaning from parts | No dictionary sense was found for this word, so its meaning is built from its parts: prefix, stem and suffix, each with its core meaning. Treat the result as a guess and check a lexicon. | — |
|  | `L5.article` | The article | ὁ, ἡ, τό marks a noun as definite and known, much like English 'the'. Greek also uses it where English does not, e.g. with abstract nouns and proper names. | 1118, 1136 |
|  | `L5.demonstrative` | Demonstratives | οὗτος 'this', ὅδε 'this here', ἐκεῖνος 'that' stand in predicate position: outside the article–noun group (οὗτος ὁ ἀνήρ or ὁ ἀνὴρ οὗτος, 'this man'). | 1238, 1176 |
|  | `L5.genitive-absolute` | Genitive absolute | A participle and its noun in the genitive, not tied to the main clause, form a loose clause of time, cause or circumstance: τοῦ ἡλίου δύντος 'when the sun had set'. | 2070 |
|  | `L5.infinitive` | Infinitive | The infinitive is a verbal noun. It completes verbs of wishing, being able, beginning, etc. (βούλομαι γράφειν 'I want to write') and follows impersonals like δεῖ and χρή. Its negative is μή. | 1966, 1989, 1985, 1971 |
|  | `L5.infinitive.subject` | Subject of an infinitive | When an infinitive has its own subject, the subject is in the accusative: κελεύω σε μένειν 'I order you to stay'. English renders it as an object plus 'to'. | 936, 1972 |
|  | `L5.interrogative` | Interrogative τίς | τίς, τί (always accented, acute never turning grave) asks 'who?' or 'what?'; τί also means 'why?'. Unaccented τις is the enclitic indefinite 'someone'. | 1262, 1263 |
|  | `L5.mood.contrary` | Unreal indicative with ἄν | A past tense of the indicative with ἄν states what would be (imperfect) or would have been (aorist) true, but is not: ἔγραψεν ἄν 'he would have written'. | 1786, 2302 |
|  | `L5.mood.potential` | Potential optative | The optative with ἄν states what may or would happen. It is a softened assertion: γράφοι ἄν 'he would write, he might write'. Its negative is οὐ. | 1824 |
|  | `L5.name.transliterate` | Proper names | Names not found in the dictionary are transliterated by the conventional Latin-based spelling: Σωκράτης → Socrates, Κῦρος → Cyrus. | — |
|  | `L5.negation` | Negation | οὐ (οὐκ, οὐχ) negates statements of fact. μή negates wishes, commands, purposes, conditions and, as a rule, infinitives and generic participles. | 2688, 2712 |
|  | `L5.participle.circumstantial` | Circumstantial participle | A participle without the article, agreeing with a noun, adds a circumstance: time, cause, manner, condition or concession. English uses a clause: λέγων 'while speaking', 'because he says'. | 2054, 2060 |
|  | `L5.participle.substantive` | Participle as a noun | With the article, a participle acts as a noun: ὁ λέγων 'the one speaking, the speaker'; οἱ φεύγοντες 'those fleeing'. | 2050, 1124 |
|  | `L5.particle` | Particles | Small words like δέ, γάρ, οὖν, μέν mark how a sentence connects to the one before. Most are postpositive: they never stand first in their clause. | 2769, 2836, 2803, 2955 |
|  | `L5.preposition` | Prepositions | A preposition takes a fixed case, and its meaning can shift with the case: παρά + genitive 'from', + dative 'beside', + accusative 'to, alongside'. | 1636, 1676 |
|  | `L5.question` | Questions | A direct question can be marked by a question word, by ἆρα, or only by the punctuation (;). English inverts subject and auxiliary. | 2636, 2650 |
|  | `L5.relative-clause` | Relative clause | A finite verb that describes a noun forms a relative clause, introduced by ὅς, ἥ, ὅ 'who, which'. | 2488 |
|  | `L5.subject` | Subject | The subject of a finite verb is in the nominative. When it is a pronoun it is normally left out, since the verb ending shows person and number. | 938, 1190 |
|  | `L5.subordinate` | Subordinate clauses | Conjunctions like ὅτι 'that, because', ἐπεί 'since, when', ὅτε 'when' and εἰ 'if' introduce clauses that depend on the main verb. | 2240, 2383, 2577 |
|  | `L5.substantive` | Adjective as a noun | With the article, an adjective acts as a noun, and its gender supplies the English noun: οἱ ἀγαθοί 'good men', τὰ καλά 'beautiful things'. | 1021, 1153 |
|  | `L5.verb` | Verb forms | A finite verb's ending shows person, number, tense, mood and voice. Tense in Greek shows aspect as well as time: the present and imperfect show ongoing action, the aorist a simple event. | 1850, 1923 |

## English → Greek

|  | rule | title | note | Smyth |
| --- | --- | --- | --- | --- |
|  | `E3.adjective` | Choosing an adjective | The English adjective is matched to a Greek lemma by its core meaning, then declined to agree with its noun in gender, number and case. | 1020 |
|  | `E3.name` | Names in Greek | An English name with a known Greek equivalent is declined as a Greek noun. Greek often puts the article before familiar names. | 1136 |
|  | `E3.noun` | Choosing a noun | The English noun is matched to the most frequent Greek lemma with that core meaning. The source shows whether the match came from the core glossary or the dictionary. | — |
|  | `E3.verb` | Choosing a verb | The English verb is matched to a Greek lemma by core meaning. Its tense, voice and person are then taken from the English sentence. | — |
|  | `E4.agreement` | Neuter plural subject | A neuter plural subject takes a singular verb: τὰ ζῷα τρέχει 'the animals run'. | 958 |
|  | `E4.condition` | Future conditions | A condition about the future ('if he comes, …') uses ἐάν + subjunctive in the if-clause and the future indicative (or an imperative) in the main clause. | 2323 |
|  | `E4.dative-of-means` | Dative of means | The instrument by which something is done is in the dative alone, with no preposition: λίθοις βάλλειν 'to pelt with stones'. | 1507 |
|  | `E4.demonstrative` | Demonstrative position | οὗτος, ὅδε and ἐκεῖνος stand in predicate position, outside the article and noun, while the noun keeps its article: οὗτος ὁ ἀνήρ. | 1176, 1178 |
|  | `E4.genitive` | Possessive genitive | The owner is in the genitive. With a definite noun it stands in attributive position, between the article and the noun: ἡ τοῦ πατρὸς οἰκία 'the father's house'. | 1297, 1154 |
|  | `E4.indirect-object` | Indirect object | The person to or for whom something is given, shown or said is in the dative, with no preposition: δίδωμι τῷ παιδὶ τὸ βιβλίον. | 1469 |
|  | `E4.infinitive` | Complementary infinitive | Verbs of wishing, trying, beginning, etc. take an infinitive to complete their meaning: βούλομαι μανθάνειν 'I want to learn'. | 1989 |
|  | `E4.interrogative` | Question words | English question words map to Greek interrogatives: who/what → τίς/τί, where → ποῦ, when → πότε, how → πῶς, why → τί or διὰ τί. | 1262 |
|  | `E4.modal` | 'Can' | Greek has no modal auxiliaries. 'can, be able' is δύναμαι with an infinitive: δύναται γράφειν 'he can write'. | 1989 |
|  | `E4.negation` | Choosing οὐ or μή | Statements of fact take οὐ (οὐκ before a smooth breathing, οὐχ before a rough one). Commands, purposes, conditions and infinitives take μή. | 2688, 137 |
|  | `E4.object-case` | Object in the genitive | Some verbs take their object in a case other than the accusative. ἀκούω takes the person heard in the genitive (and the thing heard in the accusative). | 1361 |
|  | `E4.passive` | The passive | In the passive the doer of the action, if named, is expressed by ὑπό + genitive: ὑπὸ τοῦ διδασκάλου 'by the teacher'. | 1735, 1755, 1678 |
|  | `E4.possessive` | His, her, their | Where the owner is clear, Greek shows possession with the article alone: λούει τὰς χεῖρας 'he washes his hands'. | 1121, 1196 |
|  | `E4.predicate` | Predicate adjective | With εἰμί, a predicate adjective agrees with the subject but takes no article: ὁ ἀνὴρ ἀγαθός ἐστιν 'the man is good'. | 910, 1150 |
|  | `E4.preposition` | Prepositions and case | Each English preposition is matched to a Greek one, which sets the case of its noun: in → ἐν + dative, into → εἰς + accusative, from → ἀπό/ἐκ + genitive. | 1636, 1676 |
|  | `E4.pro-drop` | Omitted subject pronoun | A subject pronoun is left out, since the verb ending carries person and number: λέγω 'I say'. It is kept only for emphasis or contrast. | 1190 |
|  | `E4.purpose` | Purpose clauses | Purpose is expressed by ἵνα with the subjunctive ('in order that'); a negative purpose by ἵνα μή or μή alone. | 2193, 2196 |
|  | `E4.question` | Questions | A question word normally stands first. A yes/no question may open with ἆρα, or be marked only by the question mark (;). | 2636, 2650 |
|  | `E4.relative` | Relative pronoun | ὅς, ἥ, ὅ takes gender and number from its antecedent, but its case from its role in its own clause. | 2501 |
|  | `E4.subordinate` | Causal and temporal clauses | Clauses of fact take the indicative: because → ὅτι, since → ἐπεί, when → ὅτε, while/until → ἕως, although → καίπερ (which goes with a participle). | 2240, 2383 |
|  | `E4.substantive` | Adjective as a noun | Where English says 'the good (people)' or 'the wise man', Greek uses the article with the adjective alone: οἱ ἀγαθοί, ὁ σοφός. | 1021, 1153 |
|  | `E4.temporal` | Indefinite future time | 'When(ever)' about the future is ὅταν (ὅτε + ἄν) with the subjunctive: ὅταν ἔλθῃ 'when he comes'. | 2401 |
|  | `E4.vocative` | Address | A person addressed is in the vocative, usually after ὦ, which is the ordinary, polite form: ὦ Σώκρατες. | 1283, 1284 |
|  | `E5.fallback` | Nearest available form | The exact form is not in the lexicon, so the nearest available tense is used. Check this word. | — |
|  | `E5.missing` | Missing form | No form of this lemma matches the needed parse, so the lemma itself is shown. Check this word. | — |

## Check my Greek

|  | rule | title | note | Smyth |
| --- | --- | --- | --- | --- |
|  | `check.accent` | Accent and breathing | An accent can stand no further back than the third syllable from the end (the antepenult), which can carry only an acute; if the last syllable is long, it can stand no further back than the penult. A word starting with a vowel needs a breathing. | 149, 163, 166 |
|  | `check.agreement` | Agreement | The article and adjective agree with their noun in gender, number and case. A finite verb agrees with its subject in person and number. | 1020, 949 |
|  | `check.ek` | ἐκ and ἐξ | The preposition is ἐκ before a consonant and ἐξ before a vowel: ἐκ τῆς πόλεως, ἐξ ἀγορᾶς. | 136 |
|  | `check.elision` | Elision | A short final vowel is usually dropped before a word beginning with a vowel and marked with an apostrophe: ἀπ' ἐμοῦ, δι' αὐτοῦ. Prose is less strict than verse. | 70 |
|  | `check.enclitic` | Enclitics | Enclitics (τις, τι, ἐστί, γε, τε, μου, σε …) lean on the word before. That word may gain a second accent or keep an acute on its last syllable, which then does not turn grave. | 181, 183 |
|  | `check.government` | Preposition and case | Each preposition takes a particular case (ἐν + dative, εἰς + accusative, ἐκ + genitive). The noun after it is in a case the preposition cannot take. | 1636 |
|  | `check.grave` | Grave accent | An acute on the last syllable becomes grave when another word follows without punctuation: καλὸς ἀνήρ but ἀνὴρ καλός. | 154 |
|  | `check.movable-nu` | Movable ν | Some endings (-σι, -ε, ἐστί) add ν before a vowel or at the end of a sentence: πᾶσιν ἔλεγεν. | 134, 135 |
|  | `check.negation` | οὐ or μή | οὐ goes with statements of fact; μή goes with commands, wishes, purpose clauses, conditions and infinitives. | 2688, 2712 |
|  | `check.ou` | οὐ, οὐκ, οὐχ | οὐ before a consonant, οὐκ before a smooth breathing, οὐχ before a rough breathing: οὐ λέγει, οὐκ ἔστι, οὐχ ἧττον. | 137 |
|  | `check.sandhi` | Changes in running text | Some words change shape next to their neighbours: elision, crasis and aspiration (ἀφ' οὗ before a rough breathing). | 70, 62, 124 |
|  | `check.unknown` | Unknown word | No analysis was found. Check the spelling, accents and breathing, or the word may be rare or post-classical. | — |
