# Keep Silver Android host classes and listener service intact under R8 minification.
-keep class io.github.lordofthesticks0.silver.SilverActivity { *; }
-keep class io.github.lordofthesticks0.silver.SilverNotificationListener { *; }
-keep class io.github.lordofthesticks0.silver.SilverDbHelper { *; }
-keep class io.github.lordofthesticks0.silver.SilverOemAdvisor { *; }
