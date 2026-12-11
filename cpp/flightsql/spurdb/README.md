<!--
Copyright 2026 Columnar Technologies Inc.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
-->

# Connecting C++ and SpurDB with ADBC

## Instructions

This example uses [SpurDB](https://github.com/onehouseinc/SpurDB/), an open-source database on object storage for AI agents that supports Arrow Flight SQL.

> [!TIP]
> If you already have a SpurDB server running, skip the steps to set up and clean up SpurDB.

### Prerequisites

1. [Install Pixi](https://pixi.prefix.dev/latest/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

### Set up SpurDB

1. [Install Rust and Cargo](https://rustup.rs/)

1. Install the SpurDB binary:

   ```sh
   cargo install spurdb
   ```

1. Start the SpurDB server:

   ```sh
   spurdb start-server --storage-path ./spurdb-data > spurdb.log 2>&1 & sleep 5
   ```

### Connect to SpurDB

1. Install the Flight SQL ADBC driver:

   ```sh
   dbc install --level user flightsql
   ```

1. Customize the C++ program `main.cpp` as needed
   - Change the connection arguments in the `AdbcDatabaseSetOption()` calls
     - `uri` is the URI of your SpurDB server. The host and port will depend on your installation (the default Arrow Flight SQL port is `8815`).
   - Change the SQL SELECT statement in `AdbcStatementSetSqlQuery()` if desired

1. Build and run the C++ program:

   Using Make:
   ```sh
   pixi run make
   ./spurdb_demo
   ```

   Or using CMake:
   ```sh
   pixi run cmake -B build
   pixi run cmake --build build
   ./build/spurdb_demo
   ```

### Clean up

1. Clean build artifacts:

   Using Make:
   ```sh
   pixi run make clean
   ```

   Using CMake:
   ```sh
   rm -rf build
   ```

1. Stop the SpurDB server:

   ```sh
   pkill spurdb
   ```

1. Delete the SpurDB data, cache, and logs:

   ```sh
   rm -rf spurdb-data spurdb-read-cache spurdb.log
   ```
