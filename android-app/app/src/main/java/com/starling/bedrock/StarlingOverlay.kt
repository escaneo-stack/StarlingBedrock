package com.starling.bedrock

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.abs

class StarlingOverlay(private val context: Context) {

    private val handler = Handler(Looper.getMainLooper())
    private lateinit var floatingControl: LinearLayout
    private lateinit var hudText: TextView
    private lateinit var menuCard: LinearLayout
    private val optionButtons = mutableMapOf<Int, Button>()
    private var hudVisible = true

    // Paleta Roja Carmesí / Gaming
    private val colorBgDark = Color.parseColor("#EE110709")
    private val colorCardDark = Color.parseColor("#FF1F0B0E")
    private val colorRowHighlight = Color.parseColor("#552D0F14")
    private val colorRedPrimary = Color.parseColor("#FFDC2626")
    private val colorRedBright = Color.parseColor("#FFFF4D4D")
    private val colorRedBorder = Color.parseColor("#AAEF4444")
    private val colorTextSoft = Color.parseColor("#FFFECACA")
    private val colorDescText = Color.parseColor("#FFFCA5A5")

    private data class OptionItem(
        val id: Int,
        val title: String,
        val description: String
    )

    @SuppressLint("ClickableViewAccessibility")
    fun attachTo(rootLayout: FrameLayout) {
        StarlingBridge.loadSavedSettings(context)

        // 1. BOTÓN FLOTANTE ROJO ARRASTRABLE + MINI HUD
        floatingControl = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }

        val floatingBtn = TextView(context).apply {
            text = "⚡"
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
            textSize = 18f
            typeface = Typeface.DEFAULT_BOLD
            background = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(colorRedPrimary)
                setStroke(3, colorRedBright)
            }
            layoutParams = LinearLayout.LayoutParams(96, 96)
        }

        hudText = TextView(context).apply {
            text = " -- FPS • -- ms • -- MB "
            setTextColor(Color.WHITE)
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setPadding(18, 8, 18, 8)
            background = createRoundedBg(Color.parseColor("#CC16080A"), 20f, colorRedBorder)
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply {
                setMargins(12, 0, 0, 0)
            }
        }

        floatingControl.addView(floatingBtn)
        floatingControl.addView(hudText)

        val floatParams = FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.WRAP_CONTENT,
            FrameLayout.LayoutParams.WRAP_CONTENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            setMargins(24, 24, 0, 0)
        }
        rootLayout.addView(floatingControl, floatParams)

        var dX = 0f
        var dY = 0f
        var startX = 0f
        var startY = 0f

        floatingBtn.setOnTouchListener { _, event ->
            when (event.action) {
                MotionEvent.ACTION_DOWN -> {
                    dX = floatingControl.x - event.rawX
                    dY = floatingControl.y - event.rawY
                    startX = event.rawX
                    startY = event.rawY
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    floatingControl.x = event.rawX + dX
                    floatingControl.y = event.rawY + dY
                    true
                }
                MotionEvent.ACTION_UP -> {
                    if (abs(event.rawX - startX) < 12 && abs(event.rawY - startY) < 12) {
                        togglePanel()
                    }
                    true
                }
                else -> false
            }
        }

        // 2. PANEL FLOTANTE ROJO CENTRAL
        menuCard = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
            setPadding(28, 24, 28, 24)
            background = createRoundedBg(colorBgDark, 28f, colorRedBright)
        }

        val header = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val title = TextView(context).apply {
            text = "🔥 STARLING BEDROCK v3.6.0"
            setTextColor(colorRedBright)
            textSize = 15f
            typeface = Typeface.DEFAULT_BOLD
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        }
        val btnClose = Button(context).apply {
            text = "✕"
            setTextColor(Color.WHITE)
            typeface = Typeface.DEFAULT_BOLD
            background = createRoundedBg(colorRedPrimary, 16f, colorRedBright)
            minimumWidth = 0
            minimumHeight = 0
            setPadding(24, 6, 24, 6)
            setOnClickListener { togglePanel() }
        }
        header.addView(title)
        header.addView(btnClose)
        menuCard.addView(header)

        // Subtítulo de ayuda para usuarios nuevos
        val tipText = TextView(context).apply {
            text = "Toca el nombre de cualquier opción para ver qué hace"
            setTextColor(colorDescText)
            textSize = 11f
            setPadding(0, 6, 0, 8)
        }
        menuCard.addView(tipText)

        // 3 Perfiles Rápidos
        val profileRow = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 10, 0, 16)
        }
        profileRow.addView(createProfileBtn("EQUILIBRADO", 0))
        profileRow.addView(createProfileBtn("PvP / PRO", 1))
        profileRow.addView(createProfileBtn("ULTRA LOW RAM", 2))
        menuCard.addView(profileRow)

        // Lista desplazable de opciones con explicaciones desplegables
        val scroll = ScrollView(context).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                500
            )
        }
        val optionsList = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
        }

        val options = listOf(
            OptionItem(2, "Escala de Resolución Interna", "Reduce la resolución 3D (85%, 75%, 65%) manteniendo los menús nítidos para ganar muchos FPS en la GPU."),
            OptionItem(1, "Desactivar VSync (FPS Libres)", "Elimina el límite de sincronización vertical para reducir el retraso táctil y liberar los FPS máximos."),
            OptionItem(3, "MediumP Shaders (Adreno 2x)", "Optimiza la precisión de los shaders de píxeles a 16-bit para duplicar velocidad en GPUs Adreno sin perder calidad visual."),
            OptionItem(4, "Fast Mipmaps (Texturas Nítidas)", "Desactiva el suavizado pesado de texturas lejanas, aliviando la carga gráfica y el consumo de memoria."),
            OptionItem(5, "Caché de Estados OpenGL ES", "Evita que el juego envíe órdenes repetidas a la tarjeta gráfica en cada fotograma, reduciendo el uso de CPU."),
            OptionItem(6, "Hardware Occlusion Culling", "Evita renderizar bloques y entidades ocultos detrás de paredes o montañas para ahorrar GPU."),
            OptionItem(7, "Reductor de Partículas (50%)", "Reduce a la mitad las partículas de humo, explosiones y pociones para evitar caídas de FPS en combate."),
            OptionItem(8, "Throttling Animaciones (Agua/Lava)", "Actualiza las texturas animadas del entorno cada 2 fotogramas para reducir micro-tirones."),
            OptionItem(13, "Ahorro de RAM en Texturas HD", "Evita generar copias extra en memoria de texturas pesadas, ideal para servidores con packs en 2–3 GB de RAM."),
            OptionItem(9, "Anclaje a Núcleos Rápidos (Big-Core)", "Fuerza al hilo principal del juego a usar solo los núcleos de alto rendimiento del procesador."),
            OptionItem(10, "Dynamic FPS (Enfriamiento Térmico)", "Baja los FPS temporalmente en menús o segundo plano para evitar sobrecalentamiento y caídas de potencia."),
            OptionItem(11, "Limpieza Automática RAM (<280MB)", "Libera memoria no utilizada automáticamente si la RAM libre cae de 280 MB para evitar que Android cierre el juego."),
            OptionItem(12, "Prioridad Alta de Hilo Principal", "Asigna mayor prioridad en Android al hilo gráfico de Minecraft para minimizar tirones."),
            OptionItem(0, "Mostrar Barra FPS / RAM", "Muestra u oculta el contador flotante de FPS, milisegundos por fotograma y memoria libre.")
        )

        for (item in options) {
            optionsList.addView(createExpandableOptionRow(item))
        }

        scroll.addView(optionsList)
        menuCard.addView(scroll)

        val menuParams = FrameLayout.LayoutParams(
            800,
            FrameLayout.LayoutParams.WRAP_CONTENT
        ).apply {
            gravity = Gravity.CENTER
        }
        rootLayout.addView(menuCard, menuParams)

        startTelemetryLoop()
    }

    private fun togglePanel() {
        val open = StarlingBridge.toggleMenu().toInt() == 1
        menuCard.visibility = if (open) View.VISIBLE else View.GONE
    }

    private fun createProfileBtn(label: String, profileId: Int): Button {
        return Button(context).apply {
            text = label
            textSize = 11f
            setTextColor(Color.WHITE)
            typeface = Typeface.DEFAULT_BOLD
            background = createRoundedBg(colorCardDark, 16f, colorRedPrimary)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply {
                setMargins(6, 0, 6, 0)
            }
            setOnClickListener {
                StarlingBridge.selectAndSaveProfile(context, profileId)
                refreshAllButtons(profileId)
            }
        }
    }

    private fun createExpandableOptionRow(item: OptionItem): LinearLayout {
        val container = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(12, 8, 12, 8)
            background = createRoundedBg(colorRowHighlight, 16f, Color.TRANSPARENT)
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply {
                setMargins(0, 4, 0, 4)
            }
        }

        val topRow = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }

        val labelContainer = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            setPadding(4, 6, 12, 6)
        }

        val arrowIndicator = TextView(context).apply {
            text = "▸ "
            setTextColor(colorRedBright)
            textSize = 12f
            typeface = Typeface.DEFAULT_BOLD
        }

        val label = TextView(context).apply {
            text = item.title
            setTextColor(colorTextSoft)
            textSize = 13f
        }

        labelContainer.addView(arrowIndicator)
        labelContainer.addView(label)

        val btn = Button(context).apply {
            text = if (item.id == 2) "65%" else "ON"
            textSize = 12f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.WHITE)
            background = createRoundedBg(colorRedPrimary, 14f, colorRedBright)
            minimumWidth = 130
            minimumHeight = 0
            setPadding(16, 8, 16, 8)
            setOnClickListener {
                val res = StarlingBridge.toggleOption(item.id)
                StarlingBridge.saveOption(context, item.id, res)
                updateButtonVisual(this, item.id, res)
                if (item.id == 0) {
                    hudVisible = res == 1
                    hudText.visibility = if (hudVisible) View.VISIBLE else View.GONE
                }
            }
        }

        val descView = TextView(context).apply {
            text = item.description
            setTextColor(colorDescText)
            textSize = 11.5f
            visibility = View.GONE
            setPadding(24, 4, 12, 6)
        }

        labelContainer.setOnClickListener {
            val isExpanded = descView.visibility == View.VISIBLE
            descView.visibility = if (isExpanded) View.GONE else View.VISIBLE
            arrowIndicator.text = if (isExpanded) "▸ " else "▾ "
        }

        optionButtons[item.id] = btn
        topRow.addView(labelContainer)
        topRow.addView(btn)

        container.addView(topRow)
        container.addView(descView)
        return container
    }

    private fun updateButtonVisual(btn: Button, optionId: Int, value: Int) {
        if (optionId == 2) {
            btn.text = "$value%"
            btn.setTextColor(Color.WHITE)
            btn.background = createRoundedBg(colorRedPrimary, 14f, colorRedBright)
        } else {
            val isOn = value == 1
            btn.text = if (isOn) "ON" else "OFF"
            btn.setTextColor(if (isOn) Color.WHITE else Color.parseColor("#FF9CA3AF"))
            btn.background = if (isOn) {
                createRoundedBg(colorRedPrimary, 14f, colorRedBright)
            } else {
                createRoundedBg(colorCardDark, 14f, Color.parseColor("#557F1D1D"))
            }
        }
    }

    private fun refreshAllButtons(profileId: Int) {
        val scale = when (profileId) {
            0 -> 85
            1 -> 75
            else -> 65
        }
        optionButtons[2]?.let { updateButtonVisual(it, 2, scale) }
        optionButtons.forEach { (id, btn) ->
            if (id != 2) {
                val active = !(profileId == 0 && (id == 7 || id == 8)) && !(profileId == 1 && id == 10)
                updateButtonVisual(btn, id, if (active) 1 else 0)
            }
        }
    }

    private fun startTelemetryLoop() {
        handler.post(object : Runnable {
            override fun run() {
                if (hudVisible) {
                    val fps = StarlingBridge.getFps()
                    val ms = StarlingBridge.getFrameTimeMs()
                    val ram = StarlingBridge.getFreeRamMb()

                    hudText.text = " $fps FPS • $ms ms • RAM: $ram MB "
                    hudText.setTextColor(
                        when {
                            ram in 1..279 -> colorRedBright
                            fps >= 45 -> Color.WHITE
                            else -> colorTextSoft
                        }
                    )
                }
                handler.postDelayed(this, 500)
            }
        })
    }

    private fun createRoundedBg(fillColor: Int, radius: Float, strokeColor: Int): GradientDrawable {
        return GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = radius
            setColor(fillColor)
            setStroke(2, strokeColor)
        }
    }
}
