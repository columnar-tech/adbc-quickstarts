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

# Connecting Ruby and ClickHouse Cloud with ADBC

## Instructions

### Prerequisites

1. [Install Ruby](https://www.ruby-lang.org/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

3. Ensure the native Arrow GLib and ADBC GLib libraries required by `red-adbc`
   are installed and discoverable. If `bundle install` reports missing `arrow`,
   `arrow-glib`, or `adbc-glib`, use the platform-specific commands below.

   <details>
   <summary>macOS with Homebrew</summary>

   ```sh
   brew install apache-arrow-glib apache-arrow-adbc-glib
   ```

   If Ruby reports a missing `.dylib`, check the Homebrew formula named in
   the error with `brew linkage --test <formula>`. If its dependencies are
   present but Ruby cannot find Homebrew's libraries, set the search path
   in the shell where you run the example.

   ```sh
   export DYLD_FALLBACK_LIBRARY_PATH="$(brew --prefix)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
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

4. Install Ruby dependencies.

   ```sh
   bundle install
   ```

   If you have multiple Ruby installations, ensure `ruby` and `bundle` resolve
   to the same installation before running this command.

5. Open your service in the ClickHouse Cloud console and select **Connect** to find its HTTPS endpoint. Have your database username and password ready. See [Obtain your Cloud connection details](https://clickhouse.com/docs/get-started/quickstarts/obtain-your-cloud-connection-details).

### Connect to ClickHouse Cloud

1. Install the ClickHouse ADBC driver.

    ```sh
    dbc install --level user clickhouse
    ```

2. Set the connection details for your service in your shell.

    ```sh
    export CLICKHOUSE_URL='https://<your-service-host>:8443'
    export CLICKHOUSE_USER='<your-username>'
    export CLICKHOUSE_PASSWORD='<your-password>'
    ```

3. Run the Ruby script.

    ```sh
    bundle exec ruby main.rb
    ```

    The query `SELECT version()` returns the server version.
