package com.oppzippy.openscq30.ui.deviceselection

/** What the device list shows about the connected device */
data class ConnectedDevice(
    val macAddress: String,
    val battery: String?,
    val charging: Boolean,
    /** only some devices can be turned off from the app */
    val canPowerOff: Boolean = false,
)
