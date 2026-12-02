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

# Connecting JavaScript and CockroachDB with ADBC

## Instructions

> [!TIP]
> If you already have a CockroachDB instance running, skip the steps to set up and clean up CockroachDB.

### Prerequisites

1. [Install Node.js](https://nodejs.org/) (version 22 or later)
   - Alternatively, you can use [Bun](https://bun.sh/) or [Deno](https://deno.com/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

### Set up CockroachDB

1. [Install Docker](https://docs.docker.com/get-started/get-docker/)

1. Start a CockroachDB instance:

   ```sh
   docker run -d --rm \
       --env COCKROACH_DATABASE=db \
       --env COCKROACH_USER=username \
       --env COCKROACH_PASSWORD=password \
       --name=roach-single \
       -p 26257:26257 \
       -p 8080:8080 \
       cockroachdb/cockroach:v25.4.2 start-single-node
   ```

### Connect to CockroachDB

1. Install the PostgreSQL ADBC driver:

   ```sh
   dbc install postgresql
   ```

1. Install dependencies:

   ```sh
   npm --prefix ../.. install
   ```

1. Customize the script `main.js` as needed
   - Change the connection arguments in `databaseOptions`
     - Format `uri` according to the [connection URI format used by PostgreSQL](https://www.postgresql.org/docs/current/libpq-connect.html#LIBPQ-CONNSTRING-URIS), or keep it as is
   - If you changed which database you're connecting to, also change the SQL SELECT statement in `stmt.setSqlQuery()`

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

Stop the Docker container running CockroachDB:

```sh
docker stop roach-single
```
