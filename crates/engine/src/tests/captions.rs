//! The names and captions a French workbook writes by itself.

use gridcraft_core::CellRef;
use serde_json::json;

use crate::Session;

fn french() -> Session {
    let mut s = Session::new();
    s.execute("app.region", json!({"region": "fr-FR"})).unwrap();
    s.new_workbook();
    s.execute("app.region", json!({"region": "fr-FR"})).unwrap();
    let rows = json!([["Ville", "Produit", "Ventes"], ["Lyon", "Thé", 3], ["Lyon", "Café", 5], ["Paris", "Thé", 2]]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s
}

/// Every text on the sheet at `i`, row by row.
fn texts(s: &Session, i: usize) -> Vec<String> {
    let sh = s.doc().unwrap().wb.sheet(i).unwrap();
    let cells = (0..40).flat_map(|r| (0..10).map(move |c| CellRef::new(r, c)));
    cells.map(|c| sh.value(c).display()).filter(|t| !t.is_empty()).collect()
}

#[test]
fn a_french_pivot_reads_like_excels() {
    let mut s = french();
    let pivot = json!({"source": "A1:C4", "destination": "E1", "rows": ["Ville", "Produit"], "values": ["Ventes"], "layout": "outline"});
    s.execute("insert.pivotTable", pivot).unwrap();
    assert_eq!(s.doc().unwrap().wb.sheet(0).unwrap().pivots[0].name, "Tableau croisé dynamique1");
    let shown = texts(&s, 0);
    for caption in ["Somme de Ventes", "Total général"] {
        assert!(shown.iter().any(|t| t == caption), "{caption}: {shown:?}");
    }
    // A recorded action finds the PivotTable by the name an English copy gave it.
    s.execute("pivot.refresh", json!({"pivot": "PivotTable1"})).unwrap();
}

#[test]
fn french_tables_sheets_and_subtotals_are_named_in_french() {
    let mut s = french();
    let name = |s: &Session| s.doc().unwrap().wb.sheet(0).unwrap().tables[0].name.clone();
    s.execute("insert.table", json!({"range": "A1:C4"})).unwrap();
    assert_eq!(name(&s), "Tableau1");
    s.execute("table.resize", json!({"table": "Table1", "range": "A1:D4"})).unwrap();
    assert!(texts(&s, 0).contains(&"Colonne1".to_string()), "{:?}", texts(&s, 0));

    let mut s = french();
    s.execute("data.subtotal", json!({"range": "A1:C4", "groupBy": "A", "function": "sum", "columns": ["C"]})).unwrap();
    let shown = texts(&s, 0);
    for caption in ["Total Lyon", "Total Paris", "Total général"] {
        assert!(shown.iter().any(|t| t == caption), "{caption}: {shown:?}");
    }
    s.execute("home.insertSheet", json!({})).unwrap();
    assert!(s.doc().unwrap().wb.sheet(1).unwrap().name.starts_with("Feuil"));
}
