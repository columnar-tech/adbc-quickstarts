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

# Connecting JavaScript and Spice.ai with ADBC

## Instructions

This example uses [Spice.ai](https://spiceai.org/), a portable, accelerated SQL query, search, and LLM-inference engine that supports Arrow Flight SQL.

> [!TIP]
> If you already have a Spice.ai runtime running, skip the steps to set up and clean up Spice.ai.

### Prerequisites

1. [Install Node.js](https://nodejs.org/) (version 22 or later)
   - Alternatively, you can use [Bun](https://bun.sh/) or [Deno](https://deno.com/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

### Set up Spice.ai

1. [Install Docker](https://docs.docker.com/get-started/get-docker/)

1. Start a Spice.ai runtime with the Spicepod `spicepod.yaml` in this directory:

   ```sh
   docker run -d --rm --name spiced -p 127.0.0.1:50051:50051 \
     -v "$PWD/spicepod.yaml:/app/spicepod.yaml:ro" \
     spiceai/spiceai:latest --flight 0.0.0.0:50051
   ```

### Connect to Spice.ai

1. Install the Flight SQL ADBC driver:

   ```sh
   dbc install flightsql
   ```

1. Install dependencies:

   ```sh
   npm --prefix ../.. install
   ```

1. Customize the script `main.js` as needed
   - Change the connection arguments in `databaseOptions`
     - `uri` is the URI of your Spice.ai runtime. The host and port will depend on your installation (the default Arrow Flight port is 50051). The protocol scheme should be `grpc` for plain connections or `grpc+tls` if your runtime is configured with TLS.
   - Change the SQL SELECT statement in `conn.query()` if desired

1. Run the script:

   **Node.js:**

   ```sh
   node main.js
   ```

   **Bun:**

   ```sh
   bun run main.js
   ```

   **Deno:**

   ```sh
   deno run --allow-ffi --allow-env main.js
   ```

### Clean up

Stop the Docker container running Spice.ai:

```sh
docker stop spiced
```
