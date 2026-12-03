package com.nanzhufeng.zhitou.poc

import android.app.job.JobParameters
import android.app.job.JobService
import android.os.Handler
import android.os.Looper
import java.util.concurrent.Executors

class PublicMarketJobService : JobService() {
    private var current: Pair<JobParameters, Long>? = null
    override fun onStartJob(params: JobParameters): Boolean {
        val token = PublicMarketBackground.begin(applicationContext) ?: return false
        current = params to token
        worker.execute {
            try { PublicMarketBackground.run(applicationContext, token) }
            finally {
                PublicMarketBackground.finish(token)
                Handler(Looper.getMainLooper()).post {
                    if (current?.second == token) { current = null; jobFinished(params, false) }
                }
            }
        }
        return true
    }
    override fun onStopJob(params: JobParameters): Boolean {
        current?.takeIf { it.first.jobId == params.jobId }?.let { PublicMarketBackground.stop(it.second); current = null }
        return PublicMarketBackground.enabled(applicationContext)
    }
    override fun onDestroy() {
        current?.let { PublicMarketBackground.stop(it.second) }; current = null
        super.onDestroy()
    }
    companion object { private val worker = Executors.newSingleThreadExecutor() }
}
