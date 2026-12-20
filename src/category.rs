use std::{cmp::Reverse, fmt};

use crate::transaction::{Transaction, TransactionType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum BudgetGroup {
    Salary,
    FixedCharge,
    Saving,
    Extra,
}

impl std::str::FromStr for BudgetGroup {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Salary" => Ok(BudgetGroup::Salary),
            "FixedCharge" => Ok(BudgetGroup::FixedCharge),
            "Saving" => Ok(BudgetGroup::Saving),
            "Extra" => Ok(BudgetGroup::Extra),
            other => Err(format!("Unknown budget group : {}", other)),
        }
    }
}

impl BudgetGroup {
    pub fn as_str(&self) -> &'static str {
        match self {
            BudgetGroup::Salary => "Salary",
            BudgetGroup::FixedCharge => "FixedCharge",
            BudgetGroup::Saving => "Saving",
            BudgetGroup::Extra => "Extra",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Behavior {
    Punctual,
    Spread,
}

impl std::str::FromStr for Behavior {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Punctual" => Ok(Behavior::Punctual),
            "Spread" => Ok(Behavior::Spread),
            other => Err(format!("Unknown behavior : {}", other)),
        }
    }
}

impl Behavior {
    pub fn as_str(&self) -> &'static str {
        match self {
            Behavior::Punctual => "Punctual",
            Behavior::Spread => "Spread",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum SearchIn {
    Name,
    Memo,
    Both,
}

impl std::str::FromStr for SearchIn {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Name" => Ok(SearchIn::Name),
            "Memo" => Ok(SearchIn::Memo),
            "Both" => Ok(SearchIn::Both),
            other => Err(format!("Unknown SearchIn type : {}", other)),
        }
    }
}

impl SearchIn {
    pub fn as_str(&self) -> &'static str {
        match self {
            SearchIn::Name => "Name",
            SearchIn::Memo => "Memo",
            SearchIn::Both => "Both",
        }
    }
}

pub struct Category {
    pub id: i64,
    pub budget_group: BudgetGroup,
    pub name: String,
    pub behavior: Behavior,
}

pub fn display_categories(categories: &[Category]) {
    let cat_max_length = categories
        .iter()
        .map(|c| c.name.chars().count())
        .max()
        .unwrap_or(10);
    let group_max_length = categories
        .iter()
        .map(|c| c.budget_group.as_str().chars().count())
        .max()
        .unwrap_or(15)
        .max("Budget Group".chars().count());
    let id_max_length = categories
        .iter()
        .map(|c| c.id.to_string().chars().count())
        .max()
        .unwrap_or(4);
    let behavior_max_length = categories
        .iter()
        .map(|c| c.behavior.as_str().chars().count())
        .max()
        .unwrap_or(10);
    println!(
        "| {:<id_max_length$} | {:<group_max_length$} | {:<cat_max_length$} | {:<behavior_max_length$} |",
        "ID", "Budget Group", "Name", "Behavior"
    );
    for c in categories {
        println!(
            "| {:<id_max_length$} | {:<group_max_length$} | {:<cat_max_length$} | {:<behavior_max_length$} |",
            c.id.to_string(),
            c.budget_group.as_str(),
            c.name,
            c.behavior.as_str()
        );
    }
}

pub struct NewRule {
    motif: String,
    search_in: SearchIn,
    direction: Option<TransactionType>,
    category_id: i64,
}

impl NewRule {
    pub fn new(
        motif: &str,
        search_in: SearchIn,
        category: i64,
        direction: Option<TransactionType>,
    ) -> Result<NewRule, String> {
        let motif = motif.trim();
        if motif.is_empty() {
            return Err("No rules can be created with empty motif".to_string());
        }
        Ok(NewRule {
            motif: motif.to_string().to_lowercase(),
            search_in,
            category_id: category,
            direction,
        })
    }
    pub fn motif(&self) -> &str {
        &self.motif
    }
    pub fn search_in(&self) -> &SearchIn {
        &self.search_in
    }
    pub fn category(&self) -> i64 {
        self.category_id
    }
    pub fn direction(&self) -> Option<TransactionType> {
        self.direction
    }
}

impl fmt::Display for NewRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.direction {
            Some(d) => write!(
                f,
                "find '{}' in {} for transaction {}",
                self.motif,
                self.search_in.as_str(),
                d.as_str()
            ),
            None => write!(f, "find '{}' in {}", self.motif, self.search_in.as_str()),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Rule {
    pub id: i64,
    pub motif: String,
    pub search_in: SearchIn,
    pub direction: Option<TransactionType>,
    pub category_id: i64,
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.direction {
            Some(d) => write!(
                f,
                "find '{}' in {} for transaction {}",
                self.motif,
                self.search_in.as_str(),
                d.as_str()
            ),
            None => write!(f, "find '{}' in {}", self.motif, self.search_in.as_str()),
        }
    }
}

impl Rule {
    pub fn from_new_rule(r: NewRule, id: i64) -> Rule {
        Rule {
            id,
            motif: r.motif,
            search_in: r.search_in,
            direction: r.direction,
            category_id: r.category_id,
        }
    }

    pub fn new(
        id: i64,
        motif: String,
        s: SearchIn,
        direction: Option<TransactionType>,
        cat_id: i64,
    ) -> Rule {
        Rule {
            id,
            motif,
            search_in: s,
            direction,
            category_id: cat_id,
        }
    }
}

pub fn find_rule<'a>(t: &Transaction, rules: &'a [Rule]) -> Option<&'a Rule> {
    let name = t.name.as_deref().unwrap_or("").to_lowercase();
    let memo = t.memo.as_deref().unwrap_or("").to_lowercase();
    rules
        .iter()
        .filter(|r| {
            motif_match(&name, &memo, r) && r.direction.is_none_or(|x| x == t.transaction_type)
        })
        .max_by_key(|x| (x.motif.chars().count(), Reverse(x.id)))
}

fn motif_match(name: &str, memo: &str, rule: &Rule) -> bool {
    match rule.search_in {
        SearchIn::Name => name.contains(&rule.motif),
        SearchIn::Memo => memo.contains(&rule.motif),
        SearchIn::Both => name.contains(&rule.motif) || memo.contains(&rule.motif),
    }
}

pub fn display_rules(rules: &[Rule], categories: &[Category]) {
    let max_id_length = rules
        .iter()
        .map(|r| r.id.to_string().chars().count())
        .max()
        .unwrap_or(4)
        .max(4);
    let motif_max_length = rules
        .iter()
        .map(|r| r.motif.chars().count())
        .max()
        .unwrap_or(10)
        .max("Motif".chars().count());
    let category_max_length = categories
        .iter()
        .map(|c| c.name.chars().count())
        .max()
        .unwrap_or("category".chars().count())
        .max("Category".chars().count());
    let search_in_length = "Search In".chars().count();
    let t_type_length = "TransactionType".chars().count();
    println!(
        "| {:>max_id_length$} | {:<motif_max_length$} | {:<search_in_length$} | TransactionType | {:<category_max_length$} |",
        "ID", "Motif", "Search In", "Category"
    );
    for r in rules {
        let cat_names = categories
            .iter()
            .find(|c| c.id == r.category_id)
            .map(|c| c.name.as_str())
            .unwrap_or("Unknown");
        let direction = r.direction.map_or("None", |f| f.as_str());
        println!(
            "| {:>max_id_length$} | {:<motif_max_length$} | {:<search_in_length$} | {:<t_type_length$} | {:<category_max_length$} |",
            r.id,
            r.motif,
            r.search_in.as_str(),
            direction,
            cat_names
        )
    }
}

#[cfg(test)]
mod tests;
