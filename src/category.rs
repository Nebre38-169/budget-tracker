use std::cmp::Reverse;

use crate::transaction::{Transaction, TransactionType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, PartialEq)]
pub struct Rule {
    pub id: i64,
    pub motif: String,
    pub search_in: SearchIn,
    pub direction: Option<TransactionType>,
    pub category_id: i64,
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

#[cfg(test)]
mod tests;
