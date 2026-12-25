package com.voidcraft.launcher

import android.app.Activity
import android.os.Bundle
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import org.json.JSONObject
import java.io.File
import java.net.URL
import kotlin.concurrent.thread

class MainActivity : Activity() {
    private lateinit var status: TextView
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        status = TextView(this).apply {
            text = "Void Launcher\nMinecraft 26.3"
            textSize = 20f
        }
        val play = Button(this).apply {
            text = "PLAY"
            setOnClickListener { download() }
        }
        setContentView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(40, 40, 40, 40)
            addView(status)
            addView(play)
        })
    }

    private fun show(text: String) {
        runOnUiThread { status.text = text }
    }
    private fun download() {
        thread {
            try {
                show("Downloading version list...")
                val manifest = JSONObject(
                    URL("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json").readText()
                )
                val versions = manifest.getJSONArray("versions")
                var versionUrl: String? = null
                for (i in 0 until versions.length()) {
                    val v = versions.getJSONObject(i)
                    if (v.getString("id") == "26.3") {
                        versionUrl = v.getString("url")
                    }
                }
                if (versionUrl == null) {
                    show("Version 26.3 not found")
                    return@thread
                }
                show("Downloading 26.3 info...")
                val info = JSONObject(URL(versionUrl).readText())
                val clientUrl = info.getJSONObject("downloads")
                    .getJSONObject("client").getString("url")

                show("Downloading client.jar...")
                val out = File(filesDir, "client.jar")
                URL(clientUrl).openStream().use { input ->
                    out.outputStream().use { input.copyTo(it) }
                }
                show("Done! 26.3 downloaded\n${out.length() / 1024 / 1024} MB")
            } catch (e: Exception) {
                show("Error: ${e.message}")
            }
        }
    }
}
