const std = @import("std");

const core = @import("core.zig");

const Key = struct {
    year: u16,
    day: u8,
    part: core.Part,
};

var durations: std.AutoHashMapUnmanaged(Key, u64) = .empty;

pub fn getDuration(year: u16, day: u8, part: core.Part) ?u64 {
    return durations.get(.{ .year = year, .day = day, .part = part });
}

pub fn setDuration(year: u16, day: u8, part: core.Part, duration: u64) void {
    durations.put(std.heap.page_allocator, .{ .year = year, .day = day, .part = part }, duration) catch return;
}
