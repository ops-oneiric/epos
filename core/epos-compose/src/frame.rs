//! E2: the semantic frame shared by the English parser (E1) and Greek
//! syntax (E4). Words are kept as English keys; E3 maps them to Greek.

#[derive(Clone, Debug, PartialEq, Default)]
pub enum NpKind {
    /// An English noun key ("farmer", "old man").
    Noun(String),
    /// An adjective used as a noun ("the good", "the Athenians").
    Adj(String),
    /// A personal pronoun: person 1–3, gender m/f/n.
    Pronoun { person: u8, gender: u8 },
    /// A proper name as written.
    Name(String),
    /// who/whom/what in a question.
    Wh(String),
    /// The relative pronoun of a relative clause (its antecedent's gap).
    Relative,
    #[default]
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dem {
    This,
    That,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Np {
    pub kind: NpKind,
    pub plural: bool,
    /// "the", a demonstrative or a possessive.
    pub definite: bool,
    pub dem: Option<Dem>,
    /// "all"/"every".
    pub all: bool,
    pub adjs: Vec<String>,
    /// "of the farmer", "the farmer's".
    pub possessor: Option<Box<Np>>,
    /// my/your/our/their/his/her: person and number of the owner.
    pub poss_pron: Option<(u8, bool)>,
    pub relative: Option<Box<Clause>>,
    /// Further conjuncts: "the slaves and the farmers".
    pub coord: Vec<Np>,
}

impl Np {
    pub fn pronoun(person: u8, plural: bool, gender: u8) -> Np {
        Np {
            kind: NpKind::Pronoun { person, gender },
            plural,
            ..Default::default()
        }
    }
    pub fn is_pronoun(&self) -> bool {
        matches!(self.kind, NpKind::Pronoun { .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Tense {
    #[default]
    Present,
    /// Simple past: aorist (imperfect for stative verbs).
    Past,
    /// Progressive or habitual past: imperfect.
    Imperfect,
    Future,
    Perfect,
    Pluperfect,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Kind {
    #[default]
    Statement,
    Question,
    Command,
    Prohibition,
    Hortatory,
    /// An infinitive complement ("to see the city").
    Infinitive,
    /// "in order to …", "so that …".
    Purpose,
    Relative,
    /// "because/when/if …": the subordinator is in `Clause::sub`.
    Subordinate,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Modal {
    /// can / be able to → δύναμαι + infinitive
    Able,
    /// must → δεῖ + accusative + infinitive
    Must,
}

/// What a relative pronoun or question word stands for in its clause.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gap {
    Subject,
    Object,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pp {
    pub prep: String,
    pub np: Np,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clause {
    pub kind: Kind,
    /// because, when, if, so that, …
    pub sub: Option<String>,
    pub subject: Option<Np>,
    /// The English verb key ("loosen", "listen to"); "be" for the copula.
    pub verb: String,
    pub tense: Tense,
    pub passive: bool,
    pub negated: bool,
    pub modal: Option<Modal>,
    pub objects: Vec<Np>,
    pub indirect: Option<Np>,
    /// Copula complement: a noun phrase or adjectives.
    pub pred_np: Option<Np>,
    pub pred_adjs: Vec<String>,
    pub preps: Vec<Pp>,
    pub adverbs: Vec<String>,
    pub agent: Option<Np>,
    /// Infinitive complement ("want to see", "order them to go").
    pub complement: Option<Box<Clause>>,
    /// Subordinate clauses, with whether each comes before the main clause.
    pub subs: Vec<(Clause, bool)>,
    /// Question word: where/when/why/how, or who/what with its role.
    pub wh: Option<String>,
    pub gap: Option<Gap>,
    /// Coordinated clauses: (conjunction, clause).
    pub coord: Vec<(String, Clause)>,
    pub vocative: Option<Np>,
}

impl Np {
    /// A compact description for traces: "the(farmer's) old man+rel".
    pub fn brief(&self) -> String {
        let mut s = String::new();
        if self.all {
            s.push_str("all ");
        }
        if self.definite {
            s.push_str("the ");
        }
        if let Some((p, pl)) = self.poss_pron {
            s.push_str(&format!("poss{p}{} ", if pl { "pl" } else { "sg" }));
        }
        for a in &self.adjs {
            s.push_str(a);
            s.push(' ');
        }
        s.push_str(&match &self.kind {
            NpKind::Noun(k) => k.clone(),
            NpKind::Adj(k) => format!("{k}(subst)"),
            NpKind::Pronoun { person, gender } => format!("pron{person}{}", *gender as char),
            NpKind::Name(n) => n.clone(),
            NpKind::Wh(w) => format!("wh:{w}"),
            NpKind::Relative => "REL".into(),
            NpKind::Empty => "∅".into(),
        });
        if self.plural {
            s.push_str("[pl]");
        }
        if let Some(o) = &self.possessor {
            s.push_str(&format!(" of({})", o.brief()));
        }
        if let Some(r) = &self.relative {
            s.push_str(&format!(" {{rel: {}}}", r.brief()));
        }
        for c in &self.coord {
            s.push_str(&format!(" & {}", c.brief()));
        }
        s
    }
}

impl Clause {
    pub fn brief(&self) -> String {
        let mut parts = vec![format!("{:?}", self.kind)];
        if let Some(s) = &self.sub {
            parts.push(format!("sub={s}"));
        }
        if let Some(w) = &self.wh {
            parts.push(format!("wh={w}"));
        }
        if let Some(s) = &self.subject {
            parts.push(format!("S=[{}]", s.brief()));
        }
        parts.push(format!(
            "V={}{}{}{}{}",
            if self.negated { "not " } else { "" },
            self.verb,
            format_args!(" {:?}", self.tense),
            if self.passive { " pass" } else { "" },
            self.modal.map(|m| format!(" {m:?}")).unwrap_or_default()
        ));
        for o in &self.objects {
            parts.push(format!("O=[{}]", o.brief()));
        }
        if let Some(i) = &self.indirect {
            parts.push(format!("IO=[{}]", i.brief()));
        }
        if let Some(p) = &self.pred_np {
            parts.push(format!("PRED=[{}]", p.brief()));
        }
        if !self.pred_adjs.is_empty() {
            parts.push(format!("PRED={}", self.pred_adjs.join("+")));
        }
        for p in &self.preps {
            parts.push(format!("{}[{}]", p.prep, p.np.brief()));
        }
        if let Some(a) = &self.agent {
            parts.push(format!("BY[{}]", a.brief()));
        }
        if !self.adverbs.is_empty() {
            parts.push(format!("ADV={}", self.adverbs.join("+")));
        }
        if let Some(g) = self.gap {
            parts.push(format!("gap={g:?}"));
        }
        if let Some(c) = &self.complement {
            parts.push(format!("COMP{{{}}}", c.brief()));
        }
        for (s, before) in &self.subs {
            parts.push(format!(
                "SUB{}{{{}}}",
                if *before { "<" } else { ">" },
                s.brief()
            ));
        }
        for (cj, c) in &self.coord {
            parts.push(format!("{cj}{{{}}}", c.brief()));
        }
        if let Some(v) = &self.vocative {
            parts.push(format!("VOC=[{}]", v.brief()));
        }
        parts.join(" ")
    }
}
