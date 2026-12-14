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

# Connecting JavaScript and SingData with ADBC

## Instructions

### Prerequisites

1. [Install Node.js](https://nodejs.org/) (version 22 or later)
   - Alternatively, you can use [Bun](https://bun.sh/) or [Deno](https://deno.com/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

3. Have a [SingData](https://www.singdata.com/) account with access to a workspace and a virtual cluster. Have the service endpoint, instance, and credentials ready. The preview driver supports Linux and Windows on x86-64 and ARM64, and macOS on Apple Silicon.

### Connect to SingData

1. Install the SingData ADBC preview driver.

   ```sh
   dbc install --pre singdata
   ```

2. Install dependencies.

   ```sh
   npm --prefix ../.. install
   ```

3. Set the connection details for your service in your shell.

   ```sh
   export SINGDATA_SERVICE='https://<your-service-endpoint>'
   export SINGDATA_WORKSPACE='<your-workspace>'
   export SINGDATA_INSTANCE='<your-instance>'
   export SINGDATA_VCLUSTER='<your-virtual-cluster>'
   export SINGDATA_USERNAME='<your-username>'
   export SINGDATA_PASSWORD='<your-password>'
   ```

4. Run the script.

   **Node.js**

   ```sh
   node main.js
   ```

   **Bun**

   ```sh
   bun run main.js
   ```

   **Deno**

   ```sh
   deno run --allow-ffi --allow-env main.js
   ```

   The query `SELECT 42 AS answer` returns one row with the value `42`.
