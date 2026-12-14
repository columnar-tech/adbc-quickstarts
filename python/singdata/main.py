# /// script
# requires-python = ">=3.10"
# dependencies = ["adbc-driver-manager>=1.9.0", "pyarrow>=20.0.0"]
# ///

import os

from adbc_driver_manager import dbapi

with (
    dbapi.connect(
        driver="singdata",
        db_kwargs={
            "singdata.service": os.environ["SINGDATA_SERVICE"],
            "singdata.workspace": os.environ["SINGDATA_WORKSPACE"],
            "singdata.instance": os.environ["SINGDATA_INSTANCE"],
            "singdata.vcluster": os.environ["SINGDATA_VCLUSTER"],
            "username": os.environ["SINGDATA_USERNAME"],
            "password": os.environ["SINGDATA_PASSWORD"],
        },
        autocommit=True,
    ) as connection,
    connection.cursor() as cursor,
):
    cursor.execute("SELECT 42 AS answer")
    table = cursor.fetch_arrow_table()

print(table)
