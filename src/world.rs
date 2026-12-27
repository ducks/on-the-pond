use crate::activity::Activity;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub type Id = usize;
pub type Genes = [u8; 5];
pub const LOCI: [&str; 5] = ["plumage", "crest", "wing", "habitat", "longevity"];
const SPECIES: [&str; 8] = [
    "Common Mallard",
    "Emberbill",
    "Mooncap",
    "Reedrunner",
    "Raincrest",
    "Foxglove",
    "Honeywing",
    "Mistling",
];
const SITES: [&str; 4] = ["Cove", "Marsh", "Inlet", "Shallows"];

pub fn hash(data: &str) -> String {
    format!("{:x}", Sha256::digest(data.as_bytes()))
}
fn seed(s: &str) -> u64 {
    u64::from_le_bytes(Sha256::digest(s.as_bytes())[..8].try_into().unwrap())
}
pub fn token(user: &str, id: u64) -> String {
    hash(&format!("pond/v1/{user}/{id}"))[..20].into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Birth {
    pub id: Id,
    pub revision: String,
    pub parents: Vec<Id>,
    pub genes: Genes,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day {
    pub day: u32,
    pub arrivals: Vec<String>,
    pub departures: Vec<String>,
    pub births: Vec<Birth>,
    pub deaths: Vec<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<Activity>,
}
#[derive(Debug)]
pub struct Duck {
    pub birth: Birth,
    pub born: u32,
    pub died: Option<u32>,
    pub generation: u32,
}
impl Duck {
    pub fn name(&self) -> &'static str {
        SPECIES[self.birth.genes[0] as usize % 8]
    }
    pub fn habitat(&self, day: u32) -> usize {
        (self.birth.genes[3] as usize + day as usize / 12) % 4
    }
    pub fn site(&self, day: u32) -> &'static str {
        SITES[self.habitat(day)]
    }
    pub fn label(&self) -> String {
        format!("#{:03} {}", self.birth.id, self.name())
    }
    pub fn stage(&self, day: u32) -> &'static str {
        if self.died.is_some() {
            "Fossil"
        } else if self.birth.id == 0 {
            "Founder"
        } else {
            match day - self.born {
                0 => "Egg",
                1..=4 => "Duckling",
                5..=29 => "Adult",
                _ => "Elder",
            }
        }
    }
}
#[derive(Default)]
pub struct World {
    pub days: Vec<Day>,
    pub ducks: Vec<Duck>,
    pub living: BTreeSet<Id>,
    pub followers: BTreeSet<String>,
    pub founders: BTreeMap<String, Id>,
    pub seen: BTreeSet<String>,
}
impl World {
    pub fn day(&self) -> u32 {
        self.days.len() as u32
    }
    pub fn season(&self) -> &'static str {
        ["Spring", "Summer", "Autumn", "Winter"][(self.day() / 12 % 4) as usize]
    }
    fn birth(&mut self, record: &mut Day, parents: Vec<Id>, genes: Genes, origin: Option<String>) {
        let id = self.ducks.len();
        let generation = parents
            .iter()
            .map(|&p| self.ducks[p].generation + 1)
            .max()
            .unwrap_or(0);
        let roots: Vec<_> = parents
            .iter()
            .map(|&p| self.ducks[p].birth.revision.as_str())
            .collect();
        let revision = hash(&format!(
            "v1:{}:{id}:{roots:?}:{genes:?}:{origin:?}",
            record.day
        ));
        if let Some(key) = &origin {
            self.founders.insert(key.clone(), id);
        }
        let birth = Birth {
            id,
            revision,
            parents,
            genes,
            origin,
        };
        record.births.push(birth.clone());
        self.ducks.push(Duck {
            birth,
            born: record.day,
            died: None,
            generation,
        });
        self.living.insert(id);
    }
    pub fn tick(&mut self, visitors: &BTreeSet<String>, activity: Option<Activity>) {
        let mut weather = 0;
        let mut cross_habitat = false;
        let mut bonus = 0;
        let mut cover = 0;
        if let Some(a) = &activity {
            self.seen.extend(a.events.keys().cloned());
            weather = a.seed();
            cross_habitat = a.count(&[crate::activity::Kind::Fork]) > 0;
            bonus = a.bonus();
            cover = a.cover();
        }
        let day = self.day() + 1;
        let mut record = Day {
            day,
            arrivals: visitors.difference(&self.followers).cloned().collect(),
            departures: self.followers.difference(visitors).cloned().collect(),
            births: vec![],
            deaths: vec![],
            activity,
        };
        self.followers = visitors.clone();
        if day == 1 {
            self.birth(&mut record, vec![], [0; 5], None);
        }
        for key in record.arrivals.clone() {
            if self.founders.contains_key(&key) {
                continue;
            }
            let bits = seed(&key);
            let genes = std::array::from_fn(|i| (bits >> (8 * i)) as u8);
            self.birth(&mut record, vec![0], genes, Some(key));
        }
        // Retain the full ancestry, including extinct lines.
        for &id in &self.living {
            let d = &mut self.ducks[id];
            if day - d.born >= 48 + u32::from(d.birth.genes[4] % 36) {
                d.died = Some(day);
                record.deaths.push(id);
            }
        }
        for id in &record.deaths {
            self.living.remove(id);
        }
        let adults: Vec<_> = self
            .living
            .iter()
            .copied()
            .filter(|&i| i == 0 || day - self.ducks[i].born >= 5)
            .collect();
        // A seasonal carrying capacity limits wild births. Visitors can always join.
        let capacity = [48, 60, 44, 36][(day / 12 % 4) as usize];
        let wild = self
            .living
            .iter()
            .filter(|&&i| self.ducks[i].birth.origin.is_none())
            .count();
        // All events influence pair selection. Merges and releases open a second nest.
        for slot in 0..=bonus {
            if adults.len() < 2 || wild + slot >= capacity + cover {
                break;
            }
            let r = seed(&format!(
                "pair/{day}/{}",
                self.ducks.last().unwrap().birth.revision
            )) ^ weather;
            let i = (r % adults.len() as u64) as usize;
            let a = adults[i];
            // Forks favor pairing across habitats.
            let mut pool: Vec<_> = adults
                .iter()
                .copied()
                .filter(|&b| {
                    b != a
                        && ((self.ducks[b].habitat(day) == self.ducks[a].habitat(day))
                            != cross_habitat)
                })
                .collect();
            if pool.is_empty() {
                pool = adults.iter().copied().filter(|&b| b != a).collect()
            }
            let b = pool[(r >> 32) as usize % pool.len()];
            // Split the four unmutated loci evenly between the parents.
            let k = (r >> 16) as usize % 5;
            let mut genes =
                std::array::from_fn(|j| self.ducks[parent_for(a, b, k, j)].birth.genes[j]);
            loop {
                genes[k] = genes[k].wrapping_add(1);
                if genes[k] != self.ducks[a].birth.genes[k]
                    && genes[k] != self.ducks[b].birth.genes[k]
                {
                    break;
                }
            }
            self.birth(&mut record, vec![a, b], genes, None);
        }
        self.days.push(record);
    }
    pub fn replay(data: &str) -> Result<Self> {
        let mut w = Self::default();
        for (idx, line) in data.lines().enumerate() {
            let day: Day = serde_json::from_str(line)
                .with_context(|| format!("invalid history line {}", idx + 1))?;
            let mut visitors = w.followers.clone();
            for key in &day.departures {
                visitors.remove(key);
            }
            for key in &day.arrivals {
                ensure!(
                    key.len() == 20 && key.bytes().all(|b| b.is_ascii_hexdigit()),
                    "invalid visitor token"
                );
                visitors.insert(key.clone());
            }
            if let Some(activity) = &day.activity {
                for id in activity.events.keys() {
                    ensure!(
                        id.len() == 24
                            && id.bytes().all(|b| b.is_ascii_hexdigit())
                            && !w.seen.contains(id),
                        "invalid or repeated activity at day {}",
                        day.day
                    );
                }
            }
            w.tick(&visitors, day.activity.clone());
            ensure!(
                w.days.last() == Some(&day),
                "replay diverged at day {}",
                idx + 1
            );
        }
        ensure!(
            w.day() > 0 && data.ends_with('\n'),
            "empty or truncated history"
        );
        Ok(w)
    }
    pub fn history(&self) -> String {
        self.days
            .iter()
            .map(|d| serde_json::to_string(d).unwrap() + "\n")
            .collect()
    }
    // The changed locus identifies the phase of the two-parent crossover.
    // Trace through equal parental alleles using the same phase as tick().
    pub fn blame(&self, mut id: Id, locus: usize) -> Id {
        while let [a, b] = self.ducks[id].birth.parents[..] {
            let k = self.mutation(id).expect("validated merge");
            if k == locus {
                break;
            }
            id = parent_for(a, b, k, locus);
        }
        id
    }
    pub fn mutation(&self, id: Id) -> Option<usize> {
        let d = &self.ducks[id].birth;
        let [a, b] = d.parents[..] else { return None };
        (0..5).find(|&k| {
            d.genes[k] != self.ducks[a].birth.genes[k] && d.genes[k] != self.ducks[b].birth.genes[k]
        })
    }
    pub fn ancestors(&self, id: Id) -> BTreeSet<Id> {
        let mut found = BTreeSet::new();
        let mut stack = vec![id];
        while let Some(i) = stack.pop() {
            if found.insert(i) {
                stack.extend(&self.ducks[i].birth.parents)
            }
        }
        found
    }
}
pub fn describe(d: &Duck) -> String {
    let parents = d
        .birth
        .parents
        .iter()
        .map(|p| format!("#{p:03}"))
        .collect::<Vec<_>>()
        .join(" + ");
    format!(
        "{}  {}  day {:03}  {} {}",
        &d.birth.revision[..8],
        d.label(),
        d.born,
        match d.birth.parents.len() {
            0 => "root",
            1 => "fork",
            _ => "merge",
        },
        parents
    )
}

fn parent_for(a: Id, b: Id, mutation: usize, locus: usize) -> Id {
    if ((locus + 5 - mutation) % 5).is_multiple_of(2) {
        a
    } else {
        b
    }
}
