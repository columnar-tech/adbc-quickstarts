plugins {
    kotlin("jvm") version "2.3.21"
    application
}

repositories {
    mavenCentral()
}

val arrowVersion = "19.0.0"
val adbcVersion = "0.24.0"

dependencies {
    implementation("org.apache.arrow:arrow-memory-core:$arrowVersion")
    implementation("org.apache.arrow:arrow-memory-netty:$arrowVersion")
    implementation("org.apache.arrow:arrow-vector:$arrowVersion")
    implementation("org.apache.arrow.adbc:adbc-core:$adbcVersion")
    implementation("org.apache.arrow.adbc:adbc-driver-manager:$adbcVersion")
    implementation("org.apache.arrow.adbc:adbc-driver-jni:$adbcVersion")
    implementation("org.slf4j:slf4j-nop:2.0.16")
}

application {
    mainClass.set("MainKt")
    // Arrow needs access to java.nio internals, plus a few flags that only exist on
    // newer JDKs to silence warnings about native access and sun.misc.Unsafe.
    val jdkVersion = JavaVersion.current()
    applicationDefaultJvmArgs =
        listOf("--add-opens=java.base/java.nio=ALL-UNNAMED") +
        (if (jdkVersion >= JavaVersion.VERSION_22) listOf("--enable-native-access=ALL-UNNAMED") else emptyList()) +
        (if (jdkVersion >= JavaVersion.VERSION_23) listOf("--sun-misc-unsafe-memory-access=allow") else emptyList())
}
