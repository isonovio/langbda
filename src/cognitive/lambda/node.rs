use crate::syntax::{FeatureSet, SyntaxValue};
use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Node<K> {
    from: Vec<SyntaxValue<K>>,
    to: Option<FeatureSet<K>>,

     // if true, when deleted
    ignore: Option<FeatureSet<K>>,
}

impl<K> Node<K> {
    pub fn has_to(&self) -> bool {
        self.to.is_some()
    }
    pub fn peek_from(&self) -> Option<&SyntaxValue<K>> {
        self.from.last()
    }
    pub fn pop_from(&mut self) -> Option<SyntaxValue<K>> {
        self.from.pop()
    }
    pub fn push_from(&mut self, new: SyntaxValue<K>) {
        self.from.push(new)
    }
}

impl<K> Node<K> {
    pub fn get_features_left_mut(&mut self) -> Option<&mut FeatureSet<K>> {
        match self.from.last_mut()? {
            SyntaxValue::Features(fs) => Some(fs),
            SyntaxValue::Item(_) => None
        }
    }
}

impl<K> From<FeatureSet<K>> for Node<K> {
    fn from(fs: FeatureSet<K>) -> Self {
        Node {
            from: Vec::new(),
            to: Some(fs),
            ignore: None
        }
    }
}

// use super::valid_entry::ValidEntry;
// impl<K> TryFrom<ValidEntry<K>> for Node<K> {
//     type Error = super::Error;

//     fn try_from(value: ValidEntry<K>) -> Result<Self, Self::Error> {
//         match value {
//             ValidEntry::Features(fs) => Ok(Node::from(fs)),
//             ValidEntry::Lambda { from, to, .. } => {
//                 let from = ValidEntry::try_into(*from)?;
//                 let to = Box::new(Node::from(to));
//                 Ok(Node::Lambda { from, to })
//             }
//         }
//     }
// }

impl<K: Display + Clone> Display for Node<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(");
        let from = self.from.clone();
        write!(f, "{}", from.into_iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>().join(", "));
        write!(f, " -> ");
        let to = self.to.clone();
        if let Some(to) = to {
            write!(f, "{}", to);
        }
        write!(f, ")");
        let ignore = self.ignore.clone();
        if let Some(ignore) = ignore {
            write!(f, ">>(ignore: {ignore})");
        }
        Ok(())
    }
}
