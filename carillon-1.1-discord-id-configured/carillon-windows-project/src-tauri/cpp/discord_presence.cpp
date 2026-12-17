#define DISCORDPP_IMPLEMENTATION
#include "discordpp.h"

#include <atomic>
#include <chrono>
#include <cstdint>
#include <memory>
#include <mutex>
#include <thread>
#include <utility>

namespace {
std::shared_ptr<discordpp::Client> g_client;
std::thread g_callbacks_thread;
std::atomic<bool> g_running{false};
std::mutex g_mutex;
}

extern "C" __declspec(dllexport) bool carillon_discord_start(std::uint64_t application_id) {
    if (application_id == 0) return false;
    std::lock_guard<std::mutex> lock(g_mutex);
    if (g_client) return true;

    g_client = std::make_shared<discordpp::Client>();
    g_client->SetApplicationId(application_id);

    discordpp::Activity activity;
    activity.SetType(discordpp::ActivityTypes::Playing);
    activity.SetDetails("Wirtualny Carillon");
    activity.SetState("Wersja 1.1");

    discordpp::ActivityTimestamps timestamps;
    timestamps.SetStart(static_cast<std::uint64_t>(std::chrono::duration_cast<std::chrono::seconds>(
        std::chrono::system_clock::now().time_since_epoch()).count()));
    activity.SetTimestamps(timestamps);

    g_client->UpdateRichPresence(std::move(activity), [](discordpp::ClientResult result) {
        if (!result.Successful()) {
            // Discord may be closed or the Application ID may be invalid.
        }
    });

    g_running.store(true);
    g_callbacks_thread = std::thread([] {
        while (g_running.load()) {
            discordpp::RunCallbacks();
            std::this_thread::sleep_for(std::chrono::milliseconds(16));
        }
    });
    return true;
}

extern "C" __declspec(dllexport) void carillon_discord_stop() {
    g_running.store(false);
    if (g_callbacks_thread.joinable()) g_callbacks_thread.join();
    std::lock_guard<std::mutex> lock(g_mutex);
    if (g_client) g_client->ClearRichPresence();
    g_client.reset();
}
