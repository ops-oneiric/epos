use epos_morph::spike_analyzer;

fn tags(word: &str) -> Vec<(String, String, bool)> {
    spike_analyzer()
        .analyze(word)
        .into_iter()
        .map(|h| (h.form.lemma.clone(), h.form.tag.clone(), h.exact))
        .collect()
}

#[test]
fn exact_single_reading() {
    assert_eq!(
        tags("ἐλύσαμεν"),
        vec![("λύω".into(), "aor.ind.act.1pl".into(), true)]
    );
}

#[test]
fn ambiguity_is_reported() {
    // τιμᾷ: present active 3sg and present middle/passive 2sg.
    let t = tags("τιμᾷ");
    assert!(t.contains(&("τιμάω".into(), "pres.ind.act.3sg".into(), true)));
    assert!(t.contains(&("τιμάω".into(), "pres.ind.mp.2sg".into(), true)));
}

#[test]
fn unaccented_input_still_found() {
    let t = tags("ανθρωπου");
    assert_eq!(t, vec![("ἄνθρωπος".into(), "gen.sg.m".into(), false)]);
}

#[test]
fn exact_matches_rank_first() {
    // λῦσαι (aor. inf.) shares its key with nothing else in the spike, but the
    // folded key λυσαι must still find it from unaccented input.
    let a = spike_analyzer();
    let hits = a.analyze("λῦσαι");
    assert!(hits[0].exact);
    assert_eq!(hits[0].form.tag, "aor.inf.act");
}

#[test]
fn grave_in_context_is_accepted() {
    let t = tags("ποταμὸν");
    assert_eq!(t, vec![("ποταμός".into(), "acc.sg.m".into(), true)]);
}

#[test]
fn unknown_word() {
    assert!(tags("φιλοσοφία").is_empty());
}
