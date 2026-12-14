// Copyright 2026 Columnar Technologies Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::env::var;

use adbc_core::options::{AdbcVersion, OptionDatabase};
use adbc_core::{Connection, Database, Driver, LOAD_FLAG_DEFAULT, Statement};
use adbc_driver_manager::ManagedDriver;
use arrow::util::pretty;
use arrow_array::RecordBatch;

fn main() {
    let mut driver = ManagedDriver::load_from_name(
        "singdata",
        None,
        AdbcVersion::default(),
        LOAD_FLAG_DEFAULT,
        None,
    )
    .expect("Failed to load driver");

    let opts = [
        (
            OptionDatabase::Other("singdata.service".into()),
            var("SINGDATA_SERVICE")
                .expect("SINGDATA_SERVICE is required")
                .into(),
        ),
        (
            OptionDatabase::Other("singdata.workspace".into()),
            var("SINGDATA_WORKSPACE")
                .expect("SINGDATA_WORKSPACE is required")
                .into(),
        ),
        (
            OptionDatabase::Other("singdata.instance".into()),
            var("SINGDATA_INSTANCE")
                .expect("SINGDATA_INSTANCE is required")
                .into(),
        ),
        (
            OptionDatabase::Other("singdata.vcluster".into()),
            var("SINGDATA_VCLUSTER")
                .expect("SINGDATA_VCLUSTER is required")
                .into(),
        ),
        (
            OptionDatabase::Username,
            var("SINGDATA_USERNAME")
                .expect("SINGDATA_USERNAME is required")
                .into(),
        ),
        (
            OptionDatabase::Password,
            var("SINGDATA_PASSWORD")
                .expect("SINGDATA_PASSWORD is required")
                .into(),
        ),
    ];
    let db = driver
        .new_database_with_opts(opts)
        .expect("Failed to create database handle");

    let mut conn = db.new_connection().expect("Failed to create connection");

    let mut statement: adbc_driver_manager::ManagedStatement = conn.new_statement().unwrap();
    statement.set_sql_query("SELECT 42 AS answer").unwrap();
    let reader = statement.execute().unwrap();
    let batches: Vec<RecordBatch> = reader.collect::<Result<_, _>>().unwrap();

    pretty::print_batches(&batches).expect("Failed to print batches");
}
