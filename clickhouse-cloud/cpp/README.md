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

# Connecting C++ and ClickHouse Cloud with ADBC

## Instructions

### Prerequisites

1. [Install Pixi](https://pixi.prefix.dev/latest/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

3. Open your service in the ClickHouse Cloud console and select **Connect** to find its HTTPS endpoint. Have your database username and password ready. See [Obtain your Cloud connection details](https://clickhouse.com/docs/get-started/quickstarts/obtain-your-cloud-connection-details).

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

3. Build and run the C++ program.

    With Make

    ```sh
    pixi run make
    ./clickhouse_cloud_demo
    ```

    With CMake

    ```sh
    pixi run cmake -B build
    pixi run cmake --build build
    ./build/clickhouse_cloud_demo
    ```

    The query `SELECT version()` returns the server version.

### Clean up

With Make

```sh
pixi run make clean
```

With CMake

```sh
rm -rf build
```
