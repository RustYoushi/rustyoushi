package org.rustyoushi.extension

import android.os.Build
import android.os.Process
import java.io.File
import java.net.JarURLConnection
import java.util.zip.ZipFile

internal object NativeReader {
    init {
        val marker = checkNotNull(NativeReader::class.java.classLoader?.getResource("rustyoushi-native.marker"))
        val jar = marker.openConnection() as JarURLConnection
        val apk = File(jar.jarFileURL.toURI())
        val supported = if (Process.is64Bit()) Build.SUPPORTED_64_BIT_ABIS else Build.SUPPORTED_32_BIT_ABIS
        ZipFile(apk).use { zip ->
            val entry = supported.firstNotNullOfOrNull { zip.getEntry("lib/$it/librustyoushi.so") }
                ?: error("rustyoushi has no library for this device")
            try {
                System.load("${apk.absolutePath}!/${entry.name}")
            } catch (_: UnsatisfiedLinkError) {
                // Mihon loads third-party APKs with an empty native library search path.
                val library = File.createTempFile("rustyoushi-", ".so")
                try {
                    library.outputStream().use { output ->
                        check(library.setReadOnly())
                        zip.getInputStream(entry).use { it.copyTo(output) }
                    }
                    System.load(library.absolutePath)
                } finally {
                    library.delete()
                }
            }
        }
    }

    @JvmStatic
    external fun execute(input: String): String
}
