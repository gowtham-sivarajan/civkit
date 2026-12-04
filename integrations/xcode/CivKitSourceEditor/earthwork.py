import civkit

result = civkit.call(
    "quantities.earthwork.average_end_area",
    method="average_end_area",
    chainages=([0, 50, 100, 150], "m"),
    cut_areas=([40, 42, 19, 34], "m^2"),
    fill_areas=([0, 0, 0, 0], "m^2"),
)
print(result)
