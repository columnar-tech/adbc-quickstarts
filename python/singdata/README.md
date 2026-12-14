# Connecting Python and SingData with ADBC

## Instructions

### Prerequisites

1. [Install uv](https://docs.astral.sh/uv/getting-started/installation/)
2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)
3. Have a [SingData](https://www.singdata.com/) account with access to a workspace and a virtual cluster. Have the service endpoint, instance, and credentials ready. The preview driver supports Linux and Windows on x86-64 and ARM64, and macOS on Apple Silicon.

### Connect to SingData

1. Install the SingData ADBC preview driver.

   ```sh
   dbc install --pre singdata
   ```

2. Set the connection details for your service in your shell.

   ```sh
   export SINGDATA_SERVICE='https://<your-service-endpoint>'
   export SINGDATA_WORKSPACE='<your-workspace>'
   export SINGDATA_INSTANCE='<your-instance>'
   export SINGDATA_VCLUSTER='<your-virtual-cluster>'
   export SINGDATA_USERNAME='<your-username>'
   export SINGDATA_PASSWORD='<your-password>'
   ```

   See the [driver documentation](https://adbc-drivers.org/drivers/singdata/#connecting) for other connection options.

3. From this directory, run the Python script.

   ```sh
   uv run main.py
   ```

   The script runs `SELECT 42 AS answer` and prints the result as a PyArrow table.
