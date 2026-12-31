package com.kaptonia.zikaron.app

import android.app.Application

class ZikaronApp : Application() {
    lateinit var host: Host
        private set

    override fun onCreate() {
        super.onCreate()
        host = Host(this)
    }
}
