//package market.femi
//
//import android.Manifest
//import android.os.Looper
//import androidx.activity.ComponentActivity
//import androidx.activity.result.contract.ActivityResultContracts
//import com.google.android.gms.location.CurrentLocationRequest
//import com.google.android.gms.location.LocationCallback
//import com.google.android.gms.location.LocationRequest
//import com.google.android.gms.location.LocationResult
//import com.google.android.gms.location.LocationServices
//import com.google.android.gms.location.Priority
//import kotlinx.coroutines.launch
//import kotlinx.coroutines.suspendCancellableCoroutine
//import kotlin.coroutines.resume
//import kotlin.coroutines.resumeWithException
//
//fun trackerState(activity: ComponentActivity): State {
//    lateinit var state: State
//    val client = LocationServices.getFusedLocationProviderClient(activity)
//    val request = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, 30_000).setMinUpdateDistanceMeters(20f).build()
//    val current = CurrentLocationRequest.Builder().setPriority(Priority.PRIORITY_HIGH_ACCURACY).setMaxUpdateAgeMillis(0).build()
//    val callback = object : LocationCallback() {
//        override fun onLocationResult(result: LocationResult) {
//            result.locations.forEach { location ->
//                state.tracker.value = location.latitude to location.longitude
//                state.scope.launch {
//                    state.geoService.createListTracker(namespace = NAMESPACE_CARE, userId = 0, lat = location.latitude, long = location.longitude, timestamp = location.time)
//                }
//            }
//        }
//    }
//    val permission = activity.registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
//        if (granted) client.requestLocationUpdates(request, callback, Looper.getMainLooper())
//    }
//    state = State(
//        startTracking = { permission.launch(Manifest.permission.ACCESS_FINE_LOCATION) },
//        stopTracking = { client.removeLocationUpdates(callback) },
//        getLocation = {
//            suspendCancellableCoroutine { continuation ->
//                client.getCurrentLocation(current, null)
//                    .addOnSuccessListener { location ->
//                        if (location == null) continuation.resumeWithException(IllegalStateException("no location: the phone gave none"))
//                        else continuation.resume(location.latitude to location.longitude)
//                    }
//                    .addOnFailureListener { e -> continuation.resumeWithException(e) }
//            }
//        },
//    )
//    return state
//}
//