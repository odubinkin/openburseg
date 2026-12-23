//! Typed gameplay data keyed by type IDs, not source memory locations.
use crate::assets::{text, AssetError, AssetSource, FileAssets, Result};
use std::{path::Path, str::FromStr};

pub mod panel;

/// Field count used to bound this operation.
pub const FIELD_COUNT: usize = 27;
/// Building count used to bound this operation.
pub const BUILDING_COUNT: usize = 19;

/// The possible family values used by catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// The field alternative for family.
    Field,
    /// The building alternative for family.
    Building,
}

/// The type stats used by the catalog module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeStats {
    /// The identifier of the object to find or update.
    pub id: u16,
    /// The resource or item name to look up.
    pub name: String,
    /// The flags that control the operation.
    pub flags: u16,
    /// The max health stored for this type stats.
    pub max_health: u16,
    /// The amount to debit or test for affordability.
    pub cost: u16,
    /// Source production duration before fixed-point scaling.
    pub build_duration: u16,
    /// The minimum technology stored for this type stats.
    pub minimum_technology: i16,
    /// The prerequisites stored for this type stats.
    pub prerequisites: u32,
    /// The required upgrade stored for this type stats.
    pub required_upgrade: i8,
    /// The house mask stored for this type stats.
    pub house_mask: u8,
}

/// The field type used by the catalog module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldType {
    /// The stats stored for this field type.
    pub stats: TypeStats,
    /// The movement flags stored for this field type.
    pub movement_flags: u16,
    /// The movement class stored for this field type.
    pub movement_class: u16,
    /// Orientation step before the source multiplication by four.
    pub turn_rate_base: u16,
    /// The reload base stored for this field type.
    pub reload_base: u16,
    /// Also used as a lifetime parameter by projectile types.
    pub attack_range: u16,
    /// The attack strength stored for this field type.
    pub attack_strength: u16,
    /// The impact effect associated with this field type, when present.
    pub impact_effect: Option<u16>,
    /// The projectile associated with this field type, when present.
    pub projectile: Option<u16>,
    /// The attack sound associated with this field type, when present.
    pub attack_sound: Option<u16>,
}

/// The building type used by the catalog module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingType {
    /// The stats stored for this building type.
    pub stats: TypeStats,
    /// Negative consumption means generation.
    pub power_consumption: i16,
    /// The footprint ID stored for this building type.
    pub footprint_id: u16,
    /// Preserve empty slots and original order; availability logic is separate.
    pub products: [Option<u16>; 10],
}

/// The type catalog used by the catalog module.
#[derive(Debug)]
pub struct TypeCatalog {
    /// The fields stored for this type catalog.
    pub fields: Vec<FieldType>,
    /// The buildings stored for this type catalog.
    pub buildings: Vec<BuildingType>,
}

/// Obtain the invalid for the catalog.
///
/// Returns the invalid.
fn invalid() -> AssetError {
    AssetError::invalid("invalid gameplay type catalog row")
}
/// Obtain the next for the catalog.
///
/// - `row` The row to read or update.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn next<T: FromStr>(row: &mut std::str::Split<'_, char>) -> Result<T> {
    row.next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())
}
/// Obtain the optional for the catalog.
///
/// - `v` A 16-bit word supplied to the optional operation.
///
/// Returns the optional if it is available.
fn optional(v: u16) -> Option<u16> {
    (v != u16::MAX).then_some(v)
}
/// Obtain the field ID for the catalog.
///
/// - `v` A 16-bit word supplied to the field ID operation.
///
/// Returns the field ID if available, or an error if the operation fails.
fn field_id(v: u16) -> Result<Option<u16>> {
    let value = optional(v);
    if value.is_some_and(|id| usize::from(id) >= FIELD_COUNT) {
        return Err(invalid());
    }
    Ok(value)
}

/// Obtain the common for the catalog.
///
/// - `row` The row to read or update.
/// - `id` The identifier of the object to find or update.
///
/// Returns the resulting `TypeStats`, or an error if the operation cannot complete.
fn common(row: &mut std::str::Split<'_, char>, id: usize) -> Result<TypeStats> {
    let stats = TypeStats {
        id: next(row)?,
        flags: next(row)?,
        max_health: next(row)?,
        cost: next(row)?,
        build_duration: next(row)?,
        minimum_technology: next(row)?,
        prerequisites: next(row)?,
        required_upgrade: next(row)?,
        house_mask: next(row)?,
        name: String::new(),
    };
    if usize::from(stats.id) != id || stats.prerequisites >> BUILDING_COUNT != 0 {
        return Err(invalid());
    }
    Ok(stats)
}

/// Obtain the name for the catalog.
///
/// - `row` The row to read or update.
///
/// Returns the resulting text, or an error if the operation cannot complete.
fn name(row: &mut std::str::Split<'_, char>) -> Result<String> {
    let value = row.next().ok_or_else(invalid)?;
    if value.is_empty()
        || value.len() > 255
        || !value.bytes().all(|b| (32..=126).contains(&b))
        || row.next().is_some()
    {
        return Err(invalid());
    }
    Ok(value.to_owned())
}

/// Obtain the rows for the catalog.
///
/// - `data` The data to process.
/// - `header` The header used by this operation.
/// - `count` The number of records or iterations to process.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn rows<'a>(data: &'a str, header: &str, count: usize) -> Result<Vec<&'a str>> {
    let mut lines = data.lines();
    if lines.next() != Some(header) {
        return Err(invalid());
    }
    let lines: Vec<_> = lines.collect();
    if lines.len() != count {
        return Err(invalid());
    }
    Ok(lines)
}

impl TypeCatalog {
    /// Decode the type catalog.
    ///
    /// - `fields` The fields used by this operation.
    /// - `buildings` The buildings used by this operation.
    ///
    /// Returns the type catalog on success, or the error that prevented it from being created.
    pub fn decode(fields: &str, buildings: &str) -> Result<Self> {
        let fields = rows(fields, "DUNE2-FIELD-TYPES 1", FIELD_COUNT)?
            .into_iter()
            .enumerate()
            .map(|(id, line)| {
                let mut row = line.split('\t');
                let stats = common(&mut row, id)?;
                let mut field = FieldType {
                    stats,
                    movement_flags: next(&mut row)?,
                    movement_class: next(&mut row)?,
                    turn_rate_base: next(&mut row)?,
                    reload_base: next(&mut row)?,
                    attack_range: next(&mut row)?,
                    attack_strength: next(&mut row)?,
                    impact_effect: optional(next(&mut row)?),
                    projectile: field_id(next(&mut row)?)?,
                    attack_sound: optional(next(&mut row)?),
                };
                if field.movement_class > 5 || field.turn_rate_base > 31 {
                    return Err(invalid());
                }
                field.stats.name = name(&mut row)?;
                Ok(field)
            })
            .collect::<Result<Vec<_>>>()?;
        let buildings = rows(buildings, "DUNE2-BUILDING-TYPES 1", BUILDING_COUNT)?
            .into_iter()
            .enumerate()
            .map(|(id, line)| {
                let mut row = line.split('\t');
                let stats = common(&mut row, id)?;
                let power_consumption = next(&mut row)?;
                let footprint_id = next(&mut row)?;
                let mut products = [None; 10];
                for product in &mut products {
                    *product = field_id(next(&mut row)?)?;
                }
                let mut building = BuildingType {
                    stats,
                    power_consumption,
                    footprint_id,
                    products,
                };
                building.stats.name = name(&mut row)?;
                Ok(building)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { fields, buildings })
    }

    /// Load the type catalog.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the type catalog on success, or the error that prevented it from being created.
    pub fn load(root: &Path) -> Result<Self> {
        Self::load_from(&FileAssets(root))
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the type catalog on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource) -> Result<Self> {
        Self::decode(
            &text(root, "gameplay/field.tsv")?,
            &text(root, "gameplay/building.tsv")?,
        )
    }

    /// Obtain the stats for the type catalog.
    ///
    /// - `family` The family used by this operation.
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the stats if it is available.
    pub fn stats(&self, family: Family, id: u16) -> Option<&TypeStats> {
        match family {
            Family::Field => self.fields.get(usize::from(id)).map(|v| &v.stats),
            Family::Building => self.buildings.get(usize::from(id)).map(|v| &v.stats),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::assets::MemoryAssets;
    use std::fmt::Write;

    pub(crate) fn authored_catalog() -> [(&'static str, String); 2] {
        let mut fields = String::from("DUNE2-FIELD-TYPES 1\n");
        for id in 0..FIELD_COUNT {
            writeln!(
                fields,
                "{id}\t19\t{}\t91\t37\t2\t5\t4\t57\t65\t1\t11\t19\t4\t23\t65535\t{}\t3\tSample rover {id}",
                151 + id,
                (id + 3) % FIELD_COUNT,
            )
            .unwrap();
        }
        let mut buildings = String::from("DUNE2-BUILDING-TYPES 1\n");
        for id in 0..BUILDING_COUNT {
            writeln!(
                buildings,
                "{id}\t5\t{}\t102\t23\t1\t9\t2\t58\t-93\t3\t2\t65535\t5\t65535\t7\t65535\t11\t65535\t13\t65535\tSample depot {id}",
                221 + id,
            )
            .unwrap();
        }
        [
            ("gameplay/field.tsv", fields),
            ("gameplay/building.tsv", buildings),
        ]
    }

    #[test]
    fn catalog_loads_authored_metadata_and_preserves_empty_product_slots() {
        let mut pack = MemoryAssets::default();
        for (name, data) in authored_catalog() {
            pack.insert(name.into(), data.into_bytes()).unwrap();
        }
        let catalog = TypeCatalog::load_from(&pack).unwrap();
        assert_eq!(catalog.fields[2].projectile, Some(5));
        assert_eq!(catalog.fields[2].impact_effect, None);
        assert_eq!(catalog.buildings[7].power_consumption, -93);
        assert_eq!(catalog.buildings[7].products[..3], [Some(2), None, Some(5)]);
        assert_eq!(catalog.stats(Family::Field, 8).unwrap().max_health, 159);
        assert_eq!(
            catalog.stats(Family::Building, 8).unwrap().name,
            "Sample depot 8"
        );
        assert!(catalog.stats(Family::Field, u16::MAX).is_none());
    }

    #[test]
    fn catalog_rejects_bad_field_positions_masks_weapons_and_names() {
        let [(_, fields), (_, buildings)] = authored_catalog();
        for invalid in ["", "DUNE2-FIELD-TYPES 1\n", "DUNE2-FIELD-TYPES 2\nwrong\n"] {
            assert!(TypeCatalog::decode(invalid, &buildings).is_err());
        }
        for (column, value) in [
            (0, "9"),
            (6, "524288"),
            (10, "6"),
            (11, "32"),
            (16, "84"),
            (18, ""),
            (18, "invalid\tattachment"),
        ] {
            let mut rows = fields.lines();
            let header = rows.next().unwrap();
            let mut cells: Vec<_> = rows.next().unwrap().split('\t').collect();
            cells[column] = value;
            let invalid = format!(
                "{header}\n{}\n{}\n",
                cells.join("\t"),
                rows.collect::<Vec<_>>().join("\n")
            );
            assert_eq!(
                TypeCatalog::decode(&invalid, &buildings)
                    .unwrap_err()
                    .to_string(),
                "invalid gameplay type catalog row"
            );
        }
    }
}
