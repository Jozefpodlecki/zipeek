use serde_json::Value;

/// A trusted, statically declared table expression (optionally with an alias).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SqlTable(&'static str);

impl SqlTable {
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }
}

/// A trusted, statically declared column identifier, optionally qualified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SqlColumn(&'static str);

impl SqlColumn {
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub fn between(self, minimum: Value, maximum: Value) -> SqlFragment {
        SqlFragment::new(format!("{} BETWEEN ? AND ?", self.0), [minimum, maximum])
    }

    pub fn asc(self) -> SqlFragment {
        SqlFragment::new(format!("{} ASC", self.0), [])
    }

    pub fn is_not_null(self) -> SqlFragment {
        SqlFragment::new(format!("{} IS NOT NULL", self.0), [])
    }

    pub fn in_values(self, values: impl IntoIterator<Item = Value>) -> SqlFragment {
        SqlFragment::membership(format!("{} IN ", self.0), "", values)
    }

    pub fn not_in_values(self, values: impl IntoIterator<Item = Value>) -> SqlFragment {
        let values: Vec<_> = values.into_iter().collect();
        if values.is_empty() {
            return SqlFragment::new("TRUE", []);
        }
        SqlFragment::membership(format!("{} NOT IN ", self.0), "", values)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SqlStatement {
    pub sql: String,
    pub parameters: Vec<Value>,
}

#[derive(Clone, Debug)]
pub struct SqlFragment(SqlStatement);

impl SqlFragment {
    pub fn new(sql: impl AsRef<str>, parameters: impl IntoIterator<Item = Value>) -> Self {
        Self(SqlStatement {
            sql: sql.as_ref().trim().to_owned(),
            parameters: parameters.into_iter().collect(),
        })
    }

    pub fn membership(
        prefix: impl AsRef<str>,
        suffix: impl AsRef<str>,
        parameters: impl IntoIterator<Item = Value>,
    ) -> Self {
        let parameters: Vec<_> = parameters.into_iter().collect();
        if parameters.is_empty() {
            return Self::new("FALSE", []);
        }
        let placeholders = vec!["?"; parameters.len()].join(", ");
        Self(SqlStatement {
            sql: format!("{}({placeholders}){}", prefix.as_ref(), suffix.as_ref()),
            parameters,
        })
    }

    pub fn any(predicates: impl IntoIterator<Item = Self>) -> Self {
        let mut fragments = Vec::new();
        let mut parameters = Vec::new();
        for predicate in predicates {
            fragments.push(predicate.0.sql);
            parameters.extend(predicate.0.parameters);
        }
        if fragments.is_empty() {
            return Self::new("FALSE", []);
        }
        Self(SqlStatement {
            sql: format!("({})", fragments.join("\n    OR ")),
            parameters,
        })
    }
}

#[derive(Clone, Debug)]
pub struct SelectQuery {
    source: SqlFragment,
    joins: Vec<SqlFragment>,
    predicates: Vec<SqlFragment>,
    ordering: Vec<SqlFragment>,
    page: Option<(u32, Option<u32>)>,
}

impl SelectQuery {
    pub fn from(source: &'static str) -> Self {
        Self::from_fragment(SqlFragment::new(source, []))
    }

    pub fn from_table(table: SqlTable) -> Self {
        Self::from(table.0)
    }

    pub fn from_fragment(source: SqlFragment) -> Self {
        Self {
            source,
            joins: Vec::new(),
            predicates: Vec::new(),
            ordering: Vec::new(),
            page: None,
        }
    }

    pub fn join(&mut self, fragment: SqlFragment) {
        self.joins.push(fragment);
    }

    pub fn filter(&mut self, predicate: SqlFragment) {
        self.predicates.push(predicate);
    }

    pub fn order_by(&mut self, expression: SqlFragment) {
        self.ordering.push(expression);
    }

    pub fn paginate(&mut self, limit: u32, offset: u32) {
        self.page = Some((limit, Some(offset)));
    }

    pub fn limit(&mut self, limit: u32) {
        self.page = Some((limit, None));
    }

    /// Count rows using the unsigned 32-bit projection shared by browser and native consumers.
    /// DuckDB rejects counts outside this range instead of truncating them.
    pub fn count(&self) -> SqlStatement {
        self.render("CAST(count(*) AS UINTEGER) AS count", false)
    }

    pub fn select(&self, projection: &'static str) -> SqlStatement {
        self.render(projection, true)
    }

    fn render(&self, projection: &str, include_page: bool) -> SqlStatement {
        let mut statement = SqlStatement {
            sql: format!("SELECT {projection}\nFROM {}", self.source.0.sql),
            parameters: self.source.0.parameters.clone(),
        };
        for join in &self.joins {
            Self::append(&mut statement, "\n", join);
        }
        for (index, predicate) in self.predicates.iter().enumerate() {
            let separator = if index == 0 { "\nWHERE " } else { "\n  AND " };
            Self::append(&mut statement, separator, predicate);
        }
        if include_page {
            for (index, expression) in self.ordering.iter().enumerate() {
                let separator = if index == 0 {
                    "\nORDER BY "
                } else {
                    ",\n         "
                };
                Self::append(&mut statement, separator, expression);
            }
            if let Some((limit, offset)) = self.page {
                statement.sql.push_str("\nLIMIT ?");
                statement.parameters.push(Value::from(limit));
                if let Some(offset) = offset {
                    statement.sql.push_str(" OFFSET ?");
                    statement.parameters.push(Value::from(offset));
                }
            }
        }
        statement
    }

    fn append(statement: &mut SqlStatement, separator: &str, fragment: &SqlFragment) {
        statement.sql.push_str(separator);
        statement.sql.push_str(&fragment.0.sql);
        statement
            .parameters
            .extend(fragment.0.parameters.iter().cloned());
    }
}
