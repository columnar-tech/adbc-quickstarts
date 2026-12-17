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

# Connecting Ruby and SingData with ADBC

## Instructions

### Prerequisites

1. [Install Ruby](https://www.ruby-lang.org/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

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

3. [Create a SingData account](https://www.singdata.com/) or be able to log in to an existing one.

### Set up SingData

1. Log into SingData Lakehouse Studio and locate a workspace and a virtual cluster you can access.

2. Under **Management → Workspace**, copy the workspace’s [JDBC connection string](https://www.singdata.com/documents/jdbc-driver). Record the instance name (the first part of the hostname), the service endpoint (the rest of the hostname), and the workspace name (the URL path without the leading slash). Use the `virtualCluster` value for the virtual cluster name. If it is not set, use the name of the virtual cluster you located earlier.

### Connect to SingData

1. Install the SingData ADBC driver:

    ```sh
    dbc install --level user --pre singdata
    ```

2. Customize the Ruby script `main.rb`:
    - Change the connection arguments in `database.set_option()`:
        - Set `singdata.service`, `singdata.workspace`, `singdata.instance`, and `singdata.vcluster` to the values you recorded earlier. Use `https://` before the service endpoint. See the [SingData ADBC driver documentation](https://adbc-drivers.org/drivers/singdata/#connecting) for details.
        - Replace the `username` and `password` placeholders with your SingData credentials.
    - Change the SQL SELECT statement in `connection.query()`, or keep it as is.

3. Run the Ruby script:

    ```sh
    bundle exec ruby main.rb
    ```
