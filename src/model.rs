use chrono::{DateTime, Duration, Local, NaiveDate, Utc};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tint {
    #[default]
    Blue,
    Cyan,
    Teal,
    Indigo,
    Amber,
}

impl Tint {
    pub const ALL: [Self; 5] = [
        Self::Blue,
        Self::Cyan,
        Self::Teal,
        Self::Indigo,
        Self::Amber,
    ];
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Subject {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub tint: Tint,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub id: u64,
    pub subject_id: u64,
    pub front: String,
    pub back: String,
    pub due: DateTime<Utc>,
    pub interval_days: u32,
    pub reviews: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub at: DateTime<Utc>,
    pub seconds: u64,
    pub subject_id: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Data {
    pub subjects: Vec<Subject>,
    pub cards: Vec<Card>,
    pub sessions: Vec<Session>,
    pub goal_minutes: u32,
    pub next_id: u64,
    pub contains_examples: bool,
    #[serde(default = "default_auto_check")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub reduce_motion: bool,
}

fn default_auto_check() -> bool {
    true
}

impl Data {
    pub fn empty() -> Self {
        Self {
            subjects: Vec::new(),
            cards: Vec::new(),
            sessions: Vec::new(),
            goal_minutes: 30,
            next_id: 1,
            contains_examples: false,
            auto_check_updates: true,
            reduce_motion: false,
        }
    }

    pub fn examples() -> Self {
        let mut data = Self::empty();
        data.contains_examples = true;
        let examples = [
            (
                "Biológia",
                "Bunky a živé organizmy",
                Tint::Teal,
                vec![
                    ("Čo je základná jednotka života?", "Bunka."),
                    (
                        "Čo je fotosyntéza?",
                        "Proces, pri ktorom rastliny využívajú svetlo na tvorbu cukrov.",
                    ),
                    (
                        "Akú funkciu má jadro bunky?",
                        "Uchováva väčšinu genetickej informácie bunky.",
                    ),
                    ("Čo je tkanivo?", "Skupina buniek s podobnou funkciou."),
                ],
            ),
            (
                "Angličtina",
                "Slovná zásoba a gramatika",
                Tint::Blue,
                vec![
                    ("Translate: although", "Hoci."),
                    ("Past tense of ‘to go’?", "Went."),
                    ("What does ‘reliable’ mean?", "Spoľahlivý."),
                    ("Translate: to improve", "Zlepšiť sa alebo zlepšiť niečo."),
                ],
            ),
            (
                "Matematika",
                "Algebra a funkcie",
                Tint::Indigo,
                vec![
                    ("Čo je lineárna funkcia?", "Funkcia tvaru f(x) = ax + b."),
                    ("Aká je hodnota 5²?", "25."),
                    (
                        "Čo vyjadruje smernica priamky?",
                        "Ako sa mení y pri zmene x o jednu jednotku.",
                    ),
                    ("Vzorec na obsah kruhu?", "S = πr²."),
                ],
            ),
        ];
        let now = Utc::now();
        for (name, description, tint, cards) in examples {
            let subject_id = data.id();
            data.subjects.push(Subject {
                id: subject_id,
                name: name.into(),
                description: description.into(),
                tint,
            });
            for (front, back) in cards {
                let id = data.id();
                data.cards.push(Card {
                    id,
                    subject_id,
                    front: front.into(),
                    back: back.into(),
                    due: now,
                    interval_days: 0,
                    reviews: 0,
                });
            }
        }
        data.sessions = vec![
            Session {
                at: now - Duration::days(2),
                seconds: 25 * 60,
                subject_id: Some(1),
            },
            Session {
                at: now - Duration::days(1),
                seconds: 20 * 60,
                subject_id: Some(6),
            },
            Session {
                at: now,
                seconds: 15 * 60,
                subject_id: Some(11),
            },
        ];
        data
    }

    pub fn id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn minutes_on(&self, date: NaiveDate) -> u64 {
        let seconds: u64 = self
            .sessions
            .iter()
            .filter(|s| s.at.with_timezone(&Local).date_naive() == date)
            .map(|s| s.seconds)
            .sum();
        seconds / 60
    }

    pub fn streak(&self) -> u32 {
        let today = Local::now().date_naive();
        let mut date = if self.minutes_on(today) > 0 {
            today
        } else {
            today - Duration::days(1)
        };
        let mut count = 0;
        while self.minutes_on(date) > 0 {
            count += 1;
            date -= Duration::days(1);
        }
        count
    }

    pub fn due_count(&self) -> usize {
        let now = Utc::now();
        self.cards.iter().filter(|c| c.due <= now).count()
    }

    pub fn card_count(&self, subject_id: u64) -> usize {
        self.cards
            .iter()
            .filter(|c| c.subject_id == subject_id)
            .count()
    }

    pub fn review(&mut self, id: u64, remembered: bool) {
        if let Some(card) = self.cards.iter_mut().find(|c| c.id == id) {
            card.reviews += 1;
            if remembered {
                card.interval_days = if card.interval_days == 0 {
                    1
                } else {
                    (card.interval_days * 2).min(60)
                };
                card.due = Utc::now() + Duration::days(i64::from(card.interval_days));
            } else {
                card.interval_days = 0;
                card.due = Utc::now() + Duration::minutes(10);
            }
        }
    }
}

pub fn data_path() -> Result<PathBuf, String> {
    ProjectDirs::from("io", "StudyBloom", "Study Bloom")
        .map(|dirs| dirs.data_local_dir().join("workspace.json"))
        .ok_or_else(|| "Nepodarilo sa nájsť priečinok pre údaje aplikácie.".into())
}

pub fn load() -> Result<Option<Data>, String> {
    let path = data_path()?;
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("Údaje sa nedajú načítať z {}. {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Údaje sa nedajú otvoriť z {}. {e}", path.display())),
    }
}

pub fn save(data: &Data) -> Result<(), String> {
    let path = data_path()?;
    let parent = path
        .parent()
        .ok_or_else(|| "Neplatná cesta k údajom.".to_string())?;
    fs::create_dir_all(parent).map_err(|e| format!("Priečinok sa nedá vytvoriť. {e}"))?;
    let bytes =
        serde_json::to_vec_pretty(data).map_err(|e| format!("Údaje sa nedajú pripraviť. {e}"))?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, bytes).map_err(|e| format!("Údaje sa nedajú zapísať. {e}"))?;
    fs::rename(&temporary, &path).map_err(|e| format!("Údaje sa nedajú uložiť. {e}"))
}
