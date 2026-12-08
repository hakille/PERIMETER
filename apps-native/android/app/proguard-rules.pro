# PERIMETER Android — ProGuard / R8 rules
# Keep UniFFI / JNA bindings when perimeter-core JNI bridge is integrated.
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keep class uniffi.perimeter.** { *; }
