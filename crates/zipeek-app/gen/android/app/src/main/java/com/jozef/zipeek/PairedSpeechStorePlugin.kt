package com.jozef.zipeek

import android.app.Activity
import android.content.Intent
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import android.util.Base64
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.InputStream
import java.io.FileNotFoundException
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import org.json.JSONObject

@InvokeArg
class PairedSpeechWriteArgs {
  var bundle: String? = null
}

@TauriPlugin
class PairedSpeechStorePlugin(private val host: Activity) : Plugin(host) {
  private val alias = "zipeek.paired-speech"
  private val storage get() = AtomicFile(File(host.noBackupFilesDir, "paired-speech.json"))
  private val provisioned get() = File(host.filesDir, "zipeek-pairing-import.json")

  private fun key(): SecretKey {
    val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    val existing = store.getKey(alias, null)
    if (existing != null) return existing as SecretKey
    val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
    generator.init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setRandomizedEncryptionRequired(true)
      .setKeySize(256)
      .build())
    return generator.generateKey()
  }

  private fun bounded(input: InputStream, limit: Int = 32768): ByteArray {
    val output = ByteArrayOutputStream()
    val buffer = ByteArray(4096)
    while (true) {
      val count = input.read(buffer)
      if (count < 0) break
      if (output.size() + count > limit) throw IllegalArgumentException("Pairing document exceeds its limit")
      output.write(buffer, 0, count)
    }
    return output.toByteArray()
  }

  @Command
  fun read(invoke: Invoke) {
    try {
      val input = try { storage.openRead() } catch (_: FileNotFoundException) {
        invoke.resolve(JSObject().put("bundle", JSONObject.NULL)); return
      }
      val stored = JSONObject(input.use { String(bounded(it, 65536), Charsets.UTF_8) })
      val cipher = Cipher.getInstance("AES/GCM/NoPadding")
      cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, Base64.decode(stored.getString("iv"), Base64.NO_WRAP)))
      val bytes = cipher.doFinal(Base64.decode(stored.getString("payload"), Base64.NO_WRAP))
      invoke.resolve(JSObject().put("bundle", String(bytes, Charsets.UTF_8)))
    } catch (_: Exception) { invoke.reject("Could not read paired speech credentials; pair again") }
  }

  @Command
  fun write(invoke: Invoke) {
    try {
      val bundle = invoke.parseArgs(PairedSpeechWriteArgs::class.java).bundle
      if (bundle == null) {
        storage.delete()
        val path = storage.baseFile.path
        if (listOf(path, "$path.bak", "$path.new").any { File(it).exists() }) throw IllegalStateException()
        invoke.resolve(); return
      }
      val bytes = bundle.toByteArray(Charsets.UTF_8)
      if (bytes.size > 32768) throw IllegalArgumentException("Pairing document exceeds its limit")
      val cipher = Cipher.getInstance("AES/GCM/NoPadding")
      cipher.init(Cipher.ENCRYPT_MODE, key())
      val value = JSONObject()
        .put("iv", Base64.encodeToString(cipher.iv, Base64.NO_WRAP))
        .put("payload", Base64.encodeToString(cipher.doFinal(bytes), Base64.NO_WRAP))
        .toString().toByteArray(Charsets.UTF_8)
      val output = storage.startWrite()
      try { output.write(value); storage.finishWrite(output) }
      catch (error: Exception) { storage.failWrite(output); throw error }
      invoke.resolve()
    } catch (_: Exception) { invoke.reject("Could not store paired speech credentials") }
  }

  @Command
  fun importDocument(invoke: Invoke) {
    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
      type = "application/json"
      addCategory(Intent.CATEGORY_OPENABLE)
    }
    startActivityForResult(invoke, intent, "pairingDocumentResult")
  }

  @ActivityCallback
  fun pairingDocumentResult(invoke: Invoke, result: ActivityResult) {
    try {
      if (result.resultCode != Activity.RESULT_OK) { invoke.reject("Pairing cancelled"); return }
      val uri = result.data?.data ?: throw IllegalArgumentException()
      val input = host.contentResolver.openInputStream(uri) ?: throw IllegalArgumentException()
      invoke.resolve(JSObject().put("bundle", input.use { String(bounded(it), Charsets.UTF_8) }))
    } catch (_: Exception) { invoke.reject("Could not read pairing document") }
  }

  @Command
  fun readProvisioned(invoke: Invoke) {
    try { invoke.resolve(JSObject().put("bundle", provisioned.inputStream().use { String(bounded(it), Charsets.UTF_8) })) }
    catch (_: Exception) { invoke.reject("No provisioned pairing document") }
  }

  @Command
  fun consumeProvisioned(invoke: Invoke) {
    if (provisioned.exists() && !provisioned.delete()) { invoke.reject("Could not remove the temporary pairing document"); return }
    invoke.resolve()
  }
}
