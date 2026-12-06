//! String comparison of SVG from ../../assets/test.json
//! This test might fail when rendering SVG changes, so regenerate the expected result
//! with new changes.

const EXPECTED_SVG: &str = r##"
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2400 1360">
<path d="M 35.29419 870.8176 L 501.1765 870.8176" fill="none" stroke="#2563eb" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 35.29419 877.4176 L 501.1765 877.4176" fill="none" stroke="#ea580c" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 501.1765 867.51764 L 967.05884 867.51764" fill="none" stroke="#2563eb" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 501.1765 874.1176 L 967.05884 874.1176" fill="none" stroke="#ea580c" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 501.1765 880.7176 L 967.05884 880.7176" fill="none" stroke="#9333ea" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 967.05884 864.2176 L 1432.9412 864.2176" fill="none" stroke="#2563eb" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 967.05884 870.8176 L 1432.9412 870.8176" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 967.05884 877.4176 L 1432.9412 877.4176" fill="none" stroke="#ea580c" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 967.05884 884.01764 L 1432.9412 884.01764" fill="none" stroke="#dc2626" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1432.9412 874.1176 L 1898.8235 874.1176" fill="none" stroke="#2563eb" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1439.5411 874.1176 L 1439.5411 1340" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1432.9412 874.1176 L 1432.9412 1340" fill="none" stroke="#ea580c" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1426.3412 874.1176 L 1426.3412 1340" fill="none" stroke="#dc2626" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1428.2743 1335.3331 L 1566.7565 1196.851 Q 1585.5016 1178.1058 1612.0112 1178.1058 L 2185.636 1178.1058 Q 2212.1458 1178.1058 2230.8909 1196.8511 L 2369.3728 1335.3331" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1432.9412 1340 L 1569.4902 1203.4509 Q 1588.2354 1184.7058 1614.745 1184.7058 L 2182.902 1184.7058 Q 2209.4119 1184.7058 2228.157 1203.451 L 2364.7058 1340" fill="none" stroke="#ea580c" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1437.608 1344.6669 L 1572.224 1210.0509 Q 1590.9691 1191.3058 1617.4788 1191.3058 L 2180.1682 1191.3058 Q 2206.678 1191.3058 2225.423 1210.051 L 2360.0388 1344.6669" fill="none" stroke="#dc2626" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 960.45886 874.1176 L 960.45886 485.88232" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 967.05884 874.1176 L 967.05884 485.88232" fill="none" stroke="#9333ea" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 973.6588 874.1176 L 973.6588 485.88232" fill="none" stroke="#dc2626" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 960.45886 485.88232 L 960.45886 20" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 967.05884 485.88232 L 967.05884 20" fill="none" stroke="#9333ea" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 973.6588 485.88232 L 973.6588 20" fill="none" stroke="#dc2626" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1432.9412 408.2353 L 1432.9412 874.1176" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 1898.8235 408.2353 L 1432.9412 408.2353" fill="none" stroke="#16a34a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 35.29419 408.2353 L 94.196075 467.13715 Q 112.941246 485.88232 112.941246 512.39197 L 112.941246 769.96094 Q 112.941246 796.4706 94.196075 815.21576 L 35.29419 874.1176" fill="none" stroke="#ea580c" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 501.1765 20 L 967.05884 20" fill="none" stroke="#9333ea" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 501.1765 1340 L 501.1765 874.1176" fill="none" stroke="#9333ea" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<path d="M 35.29419 408.2353 L 164.07863 408.2353 Q 190.5883 408.2353 209.33347 389.4901 L 482.43137 116.39222 Q 501.1765 97.64706 501.1765 71.13739 L 501.1765 20" fill="none" stroke="#9333ea" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" />
<circle cx="35.29419" cy="874.1176" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="501.1765" cy="874.1176" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="967.05884" cy="874.1176" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="1432.9412" cy="874.1176" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="1898.8235" cy="874.1176" r="12" fill="#2563eb" />

<circle cx="967.05884" cy="485.88232" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="967.05884" cy="20" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="1432.9412" cy="1340" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="2364.7058" cy="1340" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="1432.9412" cy="408.2353" r="12" fill="#16a34a" />

<circle cx="1898.8235" cy="408.2353" r="12" fill="#16a34a" />

<circle cx="35.29419" cy="408.2353" r="12" fill="white" stroke="black" stroke-width="6" />

<circle cx="501.1765" cy="20" r="12" fill="#9333ea" />

<circle cx="501.1765" cy="1340" r="12" fill="#9333ea" />

</svg>
"##;

#[test]
fn renders_test_json_to_expected_svg() {
    let json = include_str!("../../assets/test.json");
    let metro_map = metro_map_designer_core::deserialize(&json).unwrap();
    let actual = metro_map_designer_core::draw_map(
        &metro_map,
        &metro_map_designer_core::SvgOptions::default(),
    )
    .unwrap()
    .svg();

    assert_eq!(actual.trim(), EXPECTED_SVG.trim());
}
