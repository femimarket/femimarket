package market.femi

import androidx.compose.ui.window.ComposeUIViewController
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.useContents
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.launch
import platform.CoreLocation.CLLocation
import platform.CoreLocation.CLLocationManager
import platform.CoreLocation.CLLocationManagerDelegateProtocol
import platform.CoreLocation.kCLLocationAccuracyBest
import platform.Foundation.NSError
import platform.Foundation.timeIntervalSince1970
import platform.darwin.NSObject
import platform.UIKit.UIViewController

@OptIn(ExperimentalForeignApi::class)
fun MainViewController(): UIViewController {
    lateinit var state: State
    val manager = CLLocationManager()
    manager.distanceFilter = 20.0
    val delegate = object : NSObject(), CLLocationManagerDelegateProtocol {
        override fun locationManager(manager: CLLocationManager, didUpdateLocations: List<*>) {
            didUpdateLocations.filterIsInstance<CLLocation>().forEach { location ->
                val timestamp = (location.timestamp.timeIntervalSince1970 * 1000).toLong()
                location.coordinate.useContents {
                    val lat = latitude
                    val long = longitude
                    state.tracker.value = lat to long
                    state.scope.launch {
                        state.geoService.createListTracker(namespace = NAMESPACE_CARE, userId = 0, lat = lat, long = long, timestamp = timestamp)
                    }
                }
            }
        }
    }
    var answer = CompletableDeferred<Pair<Double, Double>>()
    val locator = CLLocationManager()
    locator.desiredAccuracy = kCLLocationAccuracyBest
    val located = object : NSObject(), CLLocationManagerDelegateProtocol {
        override fun locationManager(manager: CLLocationManager, didUpdateLocations: List<*>) {
            didUpdateLocations.filterIsInstance<CLLocation>().last().coordinate.useContents {
                answer.complete(latitude to longitude)
            }
        }

        override fun locationManager(manager: CLLocationManager, didFailWithError: NSError) {
            answer.completeExceptionally(IllegalStateException("no location: ${didFailWithError.localizedDescription}"))
        }
    }
    locator.delegate = located
    state = State(
        startTracking = {
            manager.delegate = delegate
            manager.requestWhenInUseAuthorization()
            manager.startUpdatingLocation()
        },
        stopTracking = { manager.stopUpdatingLocation() },
        getLocation = {
            answer = CompletableDeferred()
            locator.requestLocation()
            answer.await()
        },
    )
    return ComposeUIViewController { App(state) }
}
