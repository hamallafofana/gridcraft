//! The names a workbook gets by itself: new sheets, tables and PivotTables, and the captions a
//! PivotTable, a subtotal or a chart writes. Excel writes them in the language of its own copy;
//! here they follow the workbook's [`Region`], and stay English where no captions exist yet.
//!
//! They are document text, not interface text: once written, a name is kept as it is.

use crate::region::Region;

#[derive(Debug, PartialEq, Eq)]
pub struct Captions {
    pub sheet: &'static str,
    pub table: &'static str,
    pub pivot: &'static str,
    pub column: &'static str,
    pub series: &'static str,
    pub chart_title: &'static str,
    pub axis_title: &'static str,
    pub row_labels: &'static str,
    pub column_labels: &'static str,
    pub values: &'static str,
    pub total: &'static str,
    pub grand_total: &'static str,
    pub blank: &'static str,
    pub all: &'static str,
    pub multiple_items: &'static str,
    pub choose_fields: &'static str,
    pub quarter: &'static str,
    /// "by", "and" and "quarters" in the titles of recommended PivotTables.
    pub joiners: [&'static str; 3],
    /// A moving average trendline, `{}` being its period.
    pub moving_average: &'static str,
    /// The word before a group's name (`Total Lyon`) instead of after it (`Lyon Total`).
    prefix: bool,
    /// The function words of value fields and subtotals, by their English word.
    functions: &'static [(&'static str, &'static str)],
}

static EN: Captions = Captions {
    sheet: "Sheet",
    table: "Table",
    pivot: "PivotTable",
    column: "Column",
    series: "Series",
    chart_title: "Chart Title",
    axis_title: "Axis Title",
    row_labels: "Row Labels",
    column_labels: "Column Labels",
    values: "Values",
    total: "Total",
    grand_total: "Grand Total",
    blank: "(blank)",
    all: "(All)",
    multiple_items: "(Multiple Items)",
    choose_fields: "choose fields",
    quarter: "Qtr",
    joiners: ["by", "and", "quarters"],
    moving_average: "{} per. Mov. Avg.",
    prefix: false,
    functions: &[],
};

static FR: Captions = Captions {
    sheet: "Feuil",
    table: "Tableau",
    pivot: "Tableau croisé dynamique",
    column: "Colonne",
    series: "Série",
    chart_title: "Titre du graphique",
    axis_title: "Titre de l'axe",
    row_labels: "Étiquettes de lignes",
    column_labels: "Étiquettes de colonnes",
    values: "Valeurs",
    total: "Total",
    grand_total: "Total général",
    blank: "(vide)",
    all: "(Tous)",
    multiple_items: "(Plusieurs éléments)",
    choose_fields: "choisissez les champs",
    quarter: "Trimestre",
    joiners: ["par", "et", "trimestres"],
    moving_average: "Moy. mobile sur {} pér.",
    prefix: true,
    functions: &[
        ("Sum", "Somme"),
        ("Count", "Nombre"),
        ("Average", "Moyenne"),
        ("Max", "Max."),
        ("Min", "Min."),
        ("Product", "Produit"),
        ("Distinct Count", "Total distinct"),
        ("StdDev", "Écartype"),
        ("StdDevp", "Écartypep"),
        ("Var", "Var"),
        ("Varp", "Varp"),
        ("Linear", "Linéaire"),
        ("Power", "Puissance"),
    ],
};

impl Region {
    pub fn captions(&self) -> &'static Captions {
        if self.tag.starts_with("fr") { &FR } else { &EN }
    }
}

impl Captions {
    /// The word for a summary function, given its English word.
    pub fn function(&self, english: &'static str) -> &'static str {
        self.functions.iter().find(|(word, _)| *word == english).map_or(english, |(_, own)| own)
    }

    /// The caption of a value field: `Sum of Sales`, `Somme de Ventes`.
    pub fn function_of(&self, function: &'static str, field: &str) -> String {
        let of = if self.prefix { "de" } else { "of" };
        format!("{} {of} {field}", self.function(function))
    }

    /// The caption of a group's total: `Lyon Total`, `Total Lyon`.
    pub fn group(&self, label: &str, word: &str) -> String {
        if self.prefix { format!("{word} {label}") } else { format!("{label} {word}") }
    }

    /// The caption of the overall total for a summary function: `Grand Count`, `Nombre général`.
    pub fn grand(&self, function: &'static str) -> String {
        let word = self.function(function);
        match (self.prefix, function) {
            (false, _) => format!("Grand {word}"),
            (true, "Average") => format!("{word} générale"),
            (true, _) => format!("{word} général"),
        }
    }

    /// `name` in this language when it is an automatic English name (`Table1`): a macro or a
    /// recorded action that names one finds it whatever the language it was created in.
    pub fn own_name(&self, name: &str) -> Option<String> {
        [(EN.table, self.table), (EN.pivot, self.pivot)].into_iter().find_map(|(english, own)| {
            let number = name.strip_prefix(english)?;
            (english != own && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{own}{number}"))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::region::find;

    #[test]
    fn captions_follow_the_region() {
        let fr = find("fr-FR").unwrap().captions();
        assert_eq!(fr.function_of("Sum", "Ventes"), "Somme de Ventes");
        assert_eq!(fr.group("Lyon", fr.total), "Total Lyon");
        assert_eq!(fr.grand("Total"), "Total général");
        assert_eq!(fr.own_name("PivotTable2").as_deref(), Some("Tableau croisé dynamique2"));
        assert_eq!(fr.own_name("Table"), None);
        assert_eq!(fr.own_name("Tables1"), None);
        let en = find("en-US").unwrap().captions();
        assert_eq!(en.function_of("Sum", "Sales"), "Sum of Sales");
        assert_eq!(en.group("Lyon", "Total"), "Lyon Total");
        assert_eq!(en.grand("Count"), "Grand Count");
        assert_eq!(en.own_name("Table1"), None);
        assert_eq!(find("de-DE").unwrap().captions(), en);
    }
}
