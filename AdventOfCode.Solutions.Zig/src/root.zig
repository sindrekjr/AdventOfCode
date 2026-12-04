const std = @import("std");

const core = @import("core.zig");
const timer = @import("timer.zig");
const y2024 = @import("y2024/root.zig");
const y2025 = @import("y2025/root.zig");

export fn solve(year: u16, day: u8, part: core.Part, ptr: [*:0]const u8) callconv(.c) ?[*]u8 {
    const input = std.mem.sliceTo(ptr, 0);

    const io = std.Io.Threaded.global_single_threaded.io();

    const start_time = std.Io.Timestamp.now(io, .awake);
    const result = switch (year) {
        2024 => y2024.solve(day, part, input),
        2025 => y2025.solve(day, part, input),
        else => null,
    };
    const end_time = std.Io.Timestamp.now(io, .awake);

    if (result != null) {
        timer.setDuration(year, day, part, @intCast(start_time.durationTo(end_time).toNanoseconds()));
    }

    return result;
}

export fn getDuration(year: u16, day: u8, part: core.Part) callconv(.c) u64 {
    if (timer.getDuration(year, day, part)) |ns| {
        return ns;
    } else return 0;
}
