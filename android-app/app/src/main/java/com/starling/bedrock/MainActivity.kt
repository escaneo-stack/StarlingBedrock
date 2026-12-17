package com.starling.bedrock

import android.app.ActivityManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.WindowManager
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {

    private var overlayAdded = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setBackgroundColor(Color.parseColor("#0B0B0E"))
            setPadding(48, 48, 48, 48)
        }

        val card = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(40, 40, 40, 40)
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = 32f
                setColor(Color.parseColor("#141419"))
                setStroke(3, Color.parseColor("#E11D48"))
            }
        }

        val title = TextView(this).apply {
            text = "STARLING CLIENT"
            setTextColor(Color.parseColor("#FF3B5C"))
            textSize = 22f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
        }

        val subtitle = TextView(this).apply {
            text = "Core v4.0 • Optimización Nativa ARM64"
            setTextColor(Color.parseColor("#94A3B8"))
            textSize = 13f
            gravity = Gravity.CENTER
            setPadding(0, 6, 0, 28)
        }

        val am = getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val memInfo = ActivityManager.MemoryInfo()
        am.getMemoryInfo(memInfo)
        val totalRamMb = memInfo.totalMem / (1024 * 1024)
        val availRamMb = memInfo.availMem / (1024 * 1024)
        val mcInstalled = isMinecraftInstalled()

        val infoBox = TextView(this).apply {
            text = """
                Dispositivo: ${Build.MODEL}
                RAM Libre: $availRamMb MB / $totalRamMb MB
                Arquitectura: ${Build.SUPPORTED_ABIS.firstOrNull() ?: "arm64-v8a"}
                Minecraft Bedrock: ${if (mcInstalled) "Detectado" else "No instalado"}
            """.trimIndent()
            setTextColor(Color.WHITE)
            textSize = 13f
            setPadding(24, 20, 24, 20)
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = 20f
                setColor(Color.parseColor("#1C1619"))
            }
        }

        val btnLaunch = Button(this).apply {
            text = "INICIAR MINECRAFT OPTIMIZADO"
            setTextColor(Color.WHITE)
            textSize = 14f
            typeface = Typeface.DEFAULT_BOLD
            setPadding(24, 28, 24, 28)
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = 24f
                setColor(Color.parseColor("#E11D48"))
            }
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply {
                setMargins(0, 32, 0, 0)
            }
            setOnClickListener { handleStartClick() }
        }

        card.addView(title)
        card.addView(subtitle)
        card.addView(infoBox)
        card.addView(btnLaunch)
        root.addView(card)

        setContentView(root)
    }

    private fun handleStartClick() {
        if (!Settings.canDrawOverlays(this)) {
            Toast.makeText(this, "Activa 'Mostrar sobre otras apps' para el HUD rojo", Toast.LENGTH_LONG).show()
            val intent = Intent(
                Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                Uri.parse("package:$packageName")
            )
            startActivity(intent)
            return
        }

        try {
            showFloatingOverlay()
        } catch (e: Exception) {
            Toast.makeText(this, "Error HUD: ${e.message}", Toast.LENGTH_LONG).show()
            return
        }

        window.decorView.postDelayed({
            try {
                val launchIntent = packageManager.getLaunchIntentForPackage("com.mojang.minecraftpe")
                    ?: Intent(Intent.ACTION_MAIN).apply {
                        addCategory(Intent.CATEGORY_LAUNCHER)
                        setClassName("com.mojang.minecraftpe", "com.mojang.minecraftpe.MainActivity")
                    }
                launchIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                startActivity(launchIntent)
            } catch (e: Exception) {
                Toast.makeText(this, "HUD activo. Abre Minecraft desde tu pantalla de inicio.", Toast.LENGTH_LONG).show()
            }
        }, 250)
    }

    private fun showFloatingOverlay() {
        if (overlayAdded) return
        val wm = getSystemService(Context.WINDOW_SERVICE) as WindowManager
        val overlayRoot = FrameLayout(this)

        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = 24
            y = 24
        }

        StarlingOverlay(this, wm, overlayRoot, params).attachTo(overlayRoot)
        wm.addView(overlayRoot, params)
        overlayAdded = true
    }

    private fun isMinecraftInstalled(): Boolean {
        return try {
            packageManager.getPackageInfo("com.mojang.minecraftpe", 0)
            true
        } catch (e: Exception) {
            false
        }
    }
}
