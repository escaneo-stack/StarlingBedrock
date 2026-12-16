package com.starling.bedrock

import android.content.Context

object StarlingBridge {
    init {
        System.loadLibrary("starling_bedrock")
    }

    external fun getFps(): Int
    external fun getFrameTimeMs(): Int
    external fun getFreeRamMb(): Int
    external fun setAppBackground(inBg: Byte)
    external fun toggleMenu(): Byte
    external fun applyProfile(profileId: Int)
    external fun toggleOption(optionId: Int): Int
    external fun setOptionState(optionId: Int, value: Int)

    private const val PREFS_NAME = "starling_bedrock_prefs"

    fun loadSavedSettings(context: Context) {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        if (!prefs.contains("initialized")) {
            // Por defecto aplica el perfil Ultra Low RAM (2) ideal para 3GB RAM
            applyProfile(2)
            prefs.edit().putBoolean("initialized", true).putInt("active_profile", 2).apply()
            return
        }
        for (id in 0..13) {
            if (prefs.contains("opt_$id")) {
                setOptionState(id, prefs.getInt("opt_$id", 1))
            }
        }
    }

    fun saveOption(context: Context, optionId: Int, value: Int) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putInt("opt_$optionId", value)
            .apply()
    }

    fun selectAndSaveProfile(context: Context, profileId: Int) {
        applyProfile(profileId)
        val editor = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
        editor.putInt("active_profile", profileId)
        for (id in 0..13) {
            editor.remove("opt_$id")
        }
        editor.apply()
    }
}
