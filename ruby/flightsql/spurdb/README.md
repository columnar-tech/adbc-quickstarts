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

# Connecting Ruby and SpurDB with ADBC

## Instructions

This example uses [SpurDB](https://github.com/onehouseinc/SpurDB/), an open-source database on object storage for AI agents that supports Arrow Flight SQL.

> [!TIP]
> If you already have a SpurDB server running, skip the steps to set up and clean up SpurDB.

### Prerequisites

1. [Install Ruby](https://www.ruby-lang.org/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

1. Ensure the native Arrow GLib and ADBC GLib libraries required by `red-adbc`
   are installed and discoverable. If `bundle install` reports missing `arrow`,
   `arrow-glib`, or `adbc-glib`, use the platform-specific commands below.

   <details>
   <summary>macOS with Homebrew</summary>

   ```sh
   brew install apache-arrow-glib apache-arrow-adbc-glib
   ```

   </details>

   <details>
   <summary>Debian/Ubuntu</summary>

   ```sh
   sudo apt install libarrow-glib-dev libadbc-glib-dev
   ```

   </details>

   <details>
   <summary>RHEL-compatible distributions</summary>

   ```sh
   sudo dnf install arrow-glib-devel adbc-glib-devel
   ```

   </details>

   <details>
   <summary>Windows with RubyInstaller/MSYS2 UCRT64</summary>

   ```sh
   pacman -S --needed mingw-w64-ucrt-x86_64-arrow mingw-w64-ucrt-x86_64-arrow-adbc-glib
   ```

   If you use a different MSYS2 environment, adjust the package prefix to match
   it; for example, use `mingw-w64-x86_64-*` from the MINGW64 shell.

   </details>

1. Install Ruby dependencies:

   ```sh
   bundle install
   ```

   If you have multiple Ruby installations, ensure `ruby` and `bundle` resolve
   to the same installation before running this command.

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

1. Customize the Ruby script `main.rb` as needed
   - Change the connection arguments in `database.set_option()`
     - `uri` is the URI of your SpurDB server. The host and port will depend on your installation (the default Arrow Flight SQL port is `8815`).
   - Change the SQL SELECT statement in `connection.query()` if desired

1. Run the Ruby script:

   ```sh
   bundle exec ruby main.rb
   ```

   The output will look something like this:

   ```
   	 result
   	(int32)
   0	      2
   ```

### Clean up

1. Stop the SpurDB server:

   ```sh
   pkill spurdb
   ```

1. Delete the SpurDB data, cache, and logs:

   ```sh
   rm -rf spurdb-data spurdb-read-cache spurdb.log
   ```
