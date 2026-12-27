//! Asks whether a rule of the policy holds for values from outside, such as a file name that an
//! agent wants to write to. Every answer but `yes` counts as no.
//!
//! The values are data. A file name with quotes in it stays a file name, and can't become a part
//! of the question. The question is not recorded, so asking doesn't make the history longer.
use crate::engine::Engine;
use crate::json::{Json, obj};
use crate::kernel::{Kind, Node, Term};
use crate::syntax;

impl Engine {
    pub fn ask(&mut self, rule: &str, values: &[&str], budget: u64) -> Result<Json, String> {
        let question = match self.question(rule, values) {
            Ok(q) => q,
            Err((code, message)) => return Ok(no(code, &message)),
        };
        let mut spent = false;
        for proof in self.computed(rule).into_iter().chain(["by auto".into()]) {
            let r = self.declare(&format!("{question} := {proof}"), budget, &[])?;
            if r.str("verdict") == Some("admitted") {
                let part = |k: &str| r.get(k).cloned().unwrap_or(Json::Null);
                return Ok(obj([("answer", "yes".into()), ("steps", part("steps")), ("rests_on", part("rests_on"))]));
            }
            // Such as when what the policy declares is no rule but a function.
            if proof == "by auto" && r.str("verdict") == Some("rejected") {
                return Ok(no(r.str("code").unwrap_or("rejected"), r.str("message").unwrap_or("this is no question")));
            }
            spent |= r.str("verdict") == Some("limit");
        }
        // A search doesn't find every proof, so neither of these shows that the rule is broken.
        Ok(match spent {
            true => no("budget-spent", "this ran out of steps, so nothing is known"),
            false => no("not-shown", "Lunna 0 can't show that the rule holds for this"),
        })
    }

    /// For each form of the rule, the proof that only computes: `Eq.refl` for each condition
    /// that is an equation. It takes long texts that are too much for a search.
    fn computed(&self, rule: &str) -> Vec<String> {
        let proof = |name: &str| {
            let form = self.env.get(name).filter(|d| d.kind == Kind::Constructor)?;
            let (mut ty, mut parts) = (form.ty.clone(), String::new());
            while let Node::Pi(_, kind, rest) = ty.clone().node() {
                let mut head = kind;
                while let Node::App(f, _) = head.node() {
                    head = f;
                }
                match head.node() {
                    Node::Const(c, _) if self.env.get(&format!("{c}.refl")).is_some() => parts += &format!(" {c}.refl"),
                    _ => parts += " _",
                }
                ty = rest.clone();
            }
            Some(format!("@{name}{parts}"))
        };
        let own = format!("{rule}.");
        let mut forms: Vec<&str> = self.env.names().filter(|n| n.starts_with(&own)).collect();
        forms.sort();
        forms.into_iter().filter_map(proof).collect()
    }

    /// The question as a theorem, or why it can't be asked.
    fn question(&self, rule: &str, values: &[&str]) -> Result<String, (&'static str, String)> {
        let sealed = self.sealed_at.ok_or(("not-sealed", "the policy can still change, so its answers mean nothing yet".to_string()))?;
        // An agent can still declare things after the seal, but it doesn't make the rules.
        if !self.admitted_at(rule).is_some_and(|record| record < sealed) {
            return Err(("unknown-rule", format!("the policy has no rule `{rule}`")));
        }
        let mut ty = self.env.get(rule).map(|d| d.ty.clone());
        let mut kinds = vec![];
        while let Some(Node::Pi(_, kind, rest)) = ty.as_ref().map(Term::node) {
            kinds.push(kind.clone());
            ty = Some(rest.clone());
        }
        if kinds.len() != values.len() {
            return Err(("wrong-values", format!("`{rule}` is about {} values, and {} were given", kinds.len(), values.len())));
        }
        let written = kinds.iter().zip(values).map(|(kind, value)| match kind.node() {
            Node::Const(c, _) if &**c == "String" => Ok(syntax::quote(value)),
            Node::Const(..) if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) => Ok(value.to_string()),
            _ => Err(("wrong-values", format!("`{value}` doesn't fit: only a String and a number can be given"))),
        });
        let written = written.collect::<Result<Vec<_>, _>>()?;
        let name = (0..).map(|i| format!("question{i}")).find(|n| !self.is_taken(n) && self.env.get(n).is_none()).unwrap();
        Ok(format!("theorem {name} : @{rule} {}", written.join(" ")))
    }
}

fn no(code: &str, message: &str) -> Json {
    obj([("answer", "no".into()), ("code", code.into()), ("message", message.into())])
}
