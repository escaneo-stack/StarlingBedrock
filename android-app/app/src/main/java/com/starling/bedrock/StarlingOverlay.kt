package com.starling.bedrock

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.util.TypedValue
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.abs

class StarlingOverlay(
    private val context: Context,
    private val windowManager: WindowManager,
    private val rootView: FrameLayout,
    private val windowParams: WindowManager.LayoutParams
) {

    private val handler = Handler(Looper.getMainLooper())
    private lateinit var pillHud: LinearLayout
    private lateinit var hudText: TextView
    private lateinit var menuPanel: LinearLayout
    private lateinit var listContainer: LinearLayout
    private var hudVisible = true
    private var activeTab = 0

    // Paleta Flarial / Atlas Crimson Edition
    private val cBgMain = Color.parseColor("#F20B0B0E")
    private val cBgCard = Color.parseColor("#FF141419")
    private val cBgCardHover = Color.parseColor("#FF1C1619")
    private val cRedAccent = Color.parseColor("#FFE11D48")
    private val cRedGlow = Color.parseColor("#FFFF3B5C")
    private val cRedDim = Color.parseColor("#33E11D48")
    private val cTextWhite = Color.parseColor("#FFF8FAFC")
    private val cTextMuted = Color.parseColor("#FF94A3B8")
    private val cBorderSubtle = Color.parseColor("#28FFFFFF")

    private data class ModOption(
        val id: Int,
        val category: Int,
        val title: String,
        val desc: String
    )

    private val allOptions = listOf(
        ModOption(2, 0, "Resolución Interna", "Auto ajusta entre 65% y 85% según tus FPS reales; también puedes fijarla manual."),
        ModOption(1, 0, "FPS Desbloqueados (No VSync)", "Quita el límite vertical para reducir latencia táctil y liberar FPS máximos."),
        ModOption(3, 0, "Shaders MediumP (Adreno)", "Usa precisión de 16-bit en fragmentos para duplicar velocidad en Adreno 610."),
        ModOption(4, 0, "Mipmaps Rápidos", "Desactiva suavizado pesado en bloques lejanos para aliviar carga gráfica."),
        ModOption(5, 0, "Caché OpenGL ES", "Evita órdenes gráficas duplicadas por fotograma, bajando uso de CPU."),
        ModOption(6, 1, "Occlusion Culling", "Omite bloques y entidades ocultos tras muros o terreno."),
        ModOption(7, 1, "Reductor de Partículas", "Reduce 50% el humo y explosiones para evitar tirones en combate."),
        ModOption(8, 1, "Optimizar Animaciones", "Actualiza texturas de agua y lava cada 2 fotogramas."),
        ModOption(13, 1, "Ahorro RAM en Texturas", "Evita copias extra en memoria de packs pesados en servidores."),
        ModOption(9, 2, "Núcleos Rápidos (Big-Core)", "Ancla el hilo principal a los núcleos Kryo Gold de alto rendimiento."),
        ModOption(10, 2, "Control Térmico (CPU °C)", "Monitorea la temperatura real del procesador para evitar caídas por calor."),
        ModOption(11, 2, "Auto-Limpieza RAM (<300MB)", "Libera memoria nativa automáticamente antes de que Android cierre el juego."),
        ModOption(12, 2, "Prioridad Alta de Hilo", "Asigna prioridad alta en Android al hilo de renderizado del juego."),
        ModOption(0, 2, "Mostrar Contador HUD", "Muestra u oculta los datos de FPS, RAM y °C junto al botón rojo.")
    )

    private fun dp(value: Float): Int {
        return TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_DIP,
            value,
            context.resources.displayMetrics
        ).toInt()
    }

    @SuppressLint("ClickableViewAccessibility")
    fun attachTo(rootLayout: FrameLayout) {
        StarlingBridge.loadSavedSettings(context)

        val wrapper = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
        }

        // 1. PÍLDORA HUD COMPACTA ESTILO ATLAS / FLARIAL
        pillHud = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(6f), dp(5f), dp(12f), dp(5f))
            background = roundRect(cBgMain, dp(20f).toFloat(), cRedAccent, dp(1.2f))
        }

        val iconBadge = TextView(context).apply {
            text = "S"
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
            textSize = 12f
            typeface = Typeface.DEFAULT_BOLD
            background = roundRect(cRedAccent, dp(14f).toFloat(), Color.TRANSPARENT, 0)
            layoutParams = LinearLayout.LayoutParams(dp(26f), dp(26f))
        }

        hudText = TextView(context).apply {
            text = "-- FPS | -- MB | --°C"
            setTextColor(cTextWhite)
            textSize = 10.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
            setPadding(dp(8f), 0, 0, 0)
        }

        pillHud.addView(iconBadge)
        pillHud.addView(hudText)
        wrapper.addView(pillHud)

        var initialX = 0
        var initialY = 0
        var touchX = 0f
        var touchY = 0f

        pillHud.setOnTouchListener { _, event ->
            when (event.action) {
                MotionEvent.ACTION_DOWN -> {
                    initialX = windowParams.x
                    initialY = windowParams.y
                    touchX = event.rawX
                    touchY = event.rawY
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    windowParams.x = initialX + (event.rawX - touchX).toInt()
                    windowParams.y = initialY + (event.rawY - touchY).toInt()
                    windowManager.updateViewLayout(rootView, windowParams)
                    true
                }
                MotionEvent.ACTION_UP -> {
                    if (abs(event.rawX - touchX) < dp(6f) && abs(event.rawY - touchY) < dp(6f)) {
                        togglePanel()
                    }
                    true
                }
                else -> false
            }
        }
        // 2. PANEL COMPACTO ESTILO FLARIAL / ATLAS CLIENT
        menuPanel = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
            setPadding(dp(14f), dp(12f), dp(14f), dp(12f))
            background = roundRect(cBgMain, dp(16f).toFloat(), cRedAccent, dp(1.2f))
            layoutParams = LinearLayout.LayoutParams(dp(340f), LinearLayout.LayoutParams.WRAP_CONTENT).apply {
                setMargins(0, dp(8f), 0, 0)
            }
        }

        val topBar = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, 0, 0, dp(8f))
        }

        val brandTitle = TextView(context).apply {
            text = "STARLING CLIENT"
            setTextColor(cTextWhite)
            textSize = 13f
            typeface = Typeface.DEFAULT_BOLD
            letterSpacing = 0.08f
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        }

        val btnKillOverlay = TextView(context).apply {
            text = "Cerrar HUD"
            setTextColor(cRedGlow)
            textSize = 10f
            typeface = Typeface.DEFAULT_BOLD
            setPadding(dp(8f), dp(3f), dp(8f), dp(3f))
            background = roundRect(cRedDim, dp(8f).toFloat(), cRedAccent, 1)
            setOnClickListener {
                handler.removeCallbacksAndMessages(null)
                windowManager.removeView(rootView)
            }
        }

        val closeBtn = TextView(context).apply {
            text = "✕"
            gravity = Gravity.CENTER
            setTextColor(cTextMuted)
            textSize = 13f
            typeface = Typeface.DEFAULT_BOLD
            setPadding(dp(10f), dp(2f), dp(4f), dp(2f))
            setOnClickListener { togglePanel() }
        }

        topBar.addView(brandTitle)
        topBar.addView(btnKillOverlay)
        topBar.addView(closeBtn)
        menuPanel.addView(topBar)

        val profileBar = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 0, 0, dp(8f))
        }
        profileBar.addView(createProfileChip("Equilibrado (Auto)", 0))
        profileBar.addView(createProfileChip("PvP Pro", 1))
        profileBar.addView(createProfileChip("Ultra Low RAM", 2))
        menuPanel.addView(profileBar)

        val tabBar = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 0, 0, dp(8f))
        }
        val tabNames = listOf("Gráficos", "Mundo", "Sistema")
        val tabViews = mutableListOf<TextView>()

        tabNames.forEachIndexed { index, name ->
            val tab = TextView(context).apply {
                text = name
                gravity = Gravity.CENTER
                textSize = 11f
                typeface = Typeface.DEFAULT_BOLD
                setPadding(0, dp(6f), 0, dp(6f))
                layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply {
                    setMargins(dp(2f), 0, dp(2f), 0)
                }
                setOnClickListener {
                    activeTab = index
                    updateTabsVisual(tabViews)
                    renderCategoryOptions()
                }
            }
            tabViews.add(tab)
            tabBar.addView(tab)
        }
        updateTabsVisual(tabViews)
        menuPanel.addView(tabBar)

        val scroll = ScrollView(context).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                dp(185f)
            )
            isVerticalScrollBarEnabled = false
        }

        listContainer = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
        }
        scroll.addView(listContainer)
        menuPanel.addView(scroll)

        renderCategoryOptions()
        wrapper.addView(menuPanel)
        rootLayout.addView(wrapper)

        startTelemetryLoop()
    }

    private fun updateTabsVisual(tabs: List<TextView>) {
        tabs.forEachIndexed { idx, tv ->
            val selected = idx == activeTab
            tv.setTextColor(if (selected) Color.WHITE else cTextMuted)
            tv.background = if (selected) {
                roundRect(cRedAccent, dp(8f).toFloat(), Color.TRANSPARENT, 0)
            } else {
                roundRect(cBgCard, dp(8f).toFloat(), cBorderSubtle, 1)
            }
        }
    }

    private fun createProfileChip(label: String, profileId: Int): TextView {
        return TextView(context).apply {
            text = label
            gravity = Gravity.CENTER
            textSize = 9.5f
            setTextColor(cTextWhite)
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
            setPadding(dp(4f), dp(5f), dp(4f), dp(5f))
            background = roundRect(cBgCardHover, dp(8f).toFloat(), cRedDim, 1)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply {
                setMargins(dp(2f), 0, dp(2f), 0)
            }
            setOnClickListener {
                StarlingBridge.selectAndSaveProfile(context, profileId)
                renderCategoryOptions()
            }
        }
    }

    private fun renderCategoryOptions() {
        listContainer.removeAllViews()
        val filtered = allOptions.filter { it.category == activeTab }
        for (opt in filtered) {
            listContainer.addView(createModuleCard(opt))
        }
    }

    private fun createModuleCard(opt: ModOption): LinearLayout {
        val card = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(10f), dp(8f), dp(10f), dp(8f))
            background = roundRect(cBgCard, dp(10f).toFloat(), cBorderSubtle, 1)
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply {
                setMargins(0, dp(3f), 0, dp(3f))
            }
        }

        val row = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }

        val titleBox = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        }

        val dot = TextView(context).apply {
            text = "▸ "
            setTextColor(cRedGlow)
            textSize = 11f
        }

        val titleTv = TextView(context).apply {
            text = opt.title
            setTextColor(cTextWhite)
            textSize = 11.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        }

        titleBox.addView(dot)
        titleBox.addView(titleTv)

        val prefs = context.getSharedPreferences("starling_bedrock_prefs", Context.MODE_PRIVATE)
        val currentVal = prefs.getInt("opt_${opt.id}", if (opt.id == 2) -1 else 1)

        val badge = TextView(context).apply {
            gravity = Gravity.CENTER
            textSize = 10f
            typeface = Typeface.DEFAULT_BOLD
            setPadding(dp(10f), dp(4f), dp(10f), dp(4f))
            minimumWidth = dp(52f)
            setOnClickListener {
                val res = StarlingBridge.toggleOption(opt.id)
                StarlingBridge.saveOption(context, opt.id, res)
                updateBadgeVisual(this, opt.id, res)
                if (opt.id == 0) {
                    hudVisible = res == 1
                    hudText.visibility = if (hudVisible) View.VISIBLE else View.GONE
                }
            }
        }
        updateBadgeVisual(badge, opt.id, currentVal)

        val descTv = TextView(context).apply {
            text = opt.desc
            setTextColor(cTextMuted)
            textSize = 10f
            visibility = View.GONE
            setPadding(dp(12f), dp(5f), dp(4f), dp(2f))
        }

        titleBox.setOnClickListener {
            val open = descTv.visibility == View.VISIBLE
            descTv.visibility = if (open) View.GONE else View.VISIBLE
            dot.text = if (open) "▸ " else "▾ "
        }

        row.addView(titleBox)
        row.addView(badge)
        card.addView(row)
        card.addView(descTv)
        return card
    }

    private fun updateBadgeVisual(badge: TextView, optionId: Int, value: Int) {
        if (optionId == 2) {
            badge.text = if (value == -1) "AUTO" else "$value%"
            badge.setTextColor(Color.WHITE)
            badge.background = roundRect(cRedAccent, dp(8f).toFloat(), Color.TRANSPARENT, 0)
        } else {
            val isOn = value == 1
            badge.text = if (isOn) "ON" else "OFF"
            badge.setTextColor(if (isOn) Color.WHITE else cTextMuted)
            badge.background = if (isOn) {
                roundRect(cRedAccent, dp(8f).toFloat(), Color.TRANSPARENT, 0)
            } else {
                roundRect(cBgCardHover, dp(8f).toFloat(), cBorderSubtle, 1)
            }
        }
    }

    private fun togglePanel() {
        val open = StarlingBridge.toggleMenu().toInt() == 1
        menuPanel.visibility = if (open) View.VISIBLE else View.GONE
    }

       private fun startTelemetryLoop() {
        var frames = 0
        var lastSecNs = System.nanoTime()
        var lastFrameNs = lastSecNs

        val frameCallback = object : android.view.Choreographer.FrameCallback {
            override fun doFrame(frameTimeNanos: Long) {
                frames++
                val frameMs = ((frameTimeNanos - lastFrameNs) / 1_000_000L).toInt().coerceAtLeast(1)
                lastFrameNs = frameTimeNanos

                if (frameTimeNanos - lastSecNs >= 1_000_000_000L) {
                    StarlingBridge.reportRealFps(frames, frameMs)
                    if (hudVisible) {
                        val ram = StarlingBridge.getFreeRamMb()
                        val temp = StarlingBridge.getCpuTempC()
                        hudText.text = "$frames FPS | $ram MB | ${temp}°C"
                        hudText.setTextColor(if (ram in 1..300 || temp >= 44) cRedGlow else cTextWhite)
                    }
                    frames = 0
                    lastSecNs = frameTimeNanos
                }
                android.view.Choreographer.getInstance().postFrameCallback(this)
            }
        }
        android.view.Choreographer.getInstance().postFrameCallback(frameCallback)
    }

    private fun roundRect(fill: Int, radius: Float, stroke: Int, strokeWidth: Int): GradientDrawable {
        return GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = radius
            setColor(fill)
            if (strokeWidth > 0) setStroke(strokeWidth, stroke)
        }
    }
}
