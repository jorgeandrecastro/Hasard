#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    pgm_data0: PgmData0,
    pgm_data1: PgmData1,
    pgm_data2: PgmData2,
    pgm_data3: PgmData3,
    pgm_data4: PgmData4,
    pgm_data5: PgmData5,
    pgm_data6: PgmData6,
    pgm_data7: PgmData7,
    pgm_check_value0: PgmCheckValue0,
    pgm_check_value1: PgmCheckValue1,
    pgm_check_value2: PgmCheckValue2,
    rd_wr_dis: RdWrDis,
    rd_repeat_data0: RdRepeatData0,
    rd_repeat_data1: RdRepeatData1,
    rd_repeat_data2: RdRepeatData2,
    rd_repeat_data3: RdRepeatData3,
    rd_repeat_data4: RdRepeatData4,
    rd_mac_spi_sys_0: RdMacSpiSys0,
    rd_mac_spi_sys_1: RdMacSpiSys1,
    rd_mac_spi_sys_2: RdMacSpiSys2,
    rd_mac_spi_sys_3: RdMacSpiSys3,
    rd_mac_spi_sys_4: RdMacSpiSys4,
    rd_mac_spi_sys_5: RdMacSpiSys5,
    rd_sys_part1_data0: RdSysPart1Data0,
    rd_sys_part1_data1: RdSysPart1Data1,
    rd_sys_part1_data2: RdSysPart1Data2,
    rd_sys_part1_data3: RdSysPart1Data3,
    rd_sys_part1_data4: RdSysPart1Data4,
    rd_sys_part1_data5: RdSysPart1Data5,
    rd_sys_part1_data6: RdSysPart1Data6,
    rd_sys_part1_data7: RdSysPart1Data7,
    rd_usr_data0: RdUsrData0,
    rd_usr_data1: RdUsrData1,
    rd_usr_data2: RdUsrData2,
    rd_usr_data3: RdUsrData3,
    rd_usr_data4: RdUsrData4,
    rd_usr_data5: RdUsrData5,
    rd_usr_data6: RdUsrData6,
    rd_usr_data7: RdUsrData7,
    rd_key0_data0: RdKey0Data0,
    rd_key0_data1: RdKey0Data1,
    rd_key0_data2: RdKey0Data2,
    rd_key0_data3: RdKey0Data3,
    rd_key0_data4: RdKey0Data4,
    rd_key0_data5: RdKey0Data5,
    rd_key0_data6: RdKey0Data6,
    rd_key0_data7: RdKey0Data7,
    rd_key1_data0: RdKey1Data0,
    rd_key1_data1: RdKey1Data1,
    rd_key1_data2: RdKey1Data2,
    rd_key1_data3: RdKey1Data3,
    rd_key1_data4: RdKey1Data4,
    rd_key1_data5: RdKey1Data5,
    rd_key1_data6: RdKey1Data6,
    rd_key1_data7: RdKey1Data7,
    rd_key2_data0: RdKey2Data0,
    rd_key2_data1: RdKey2Data1,
    rd_key2_data2: RdKey2Data2,
    rd_key2_data3: RdKey2Data3,
    rd_key2_data4: RdKey2Data4,
    rd_key2_data5: RdKey2Data5,
    rd_key2_data6: RdKey2Data6,
    rd_key2_data7: RdKey2Data7,
    rd_key3_data0: RdKey3Data0,
    rd_key3_data1: RdKey3Data1,
    rd_key3_data2: RdKey3Data2,
    rd_key3_data3: RdKey3Data3,
    rd_key3_data4: RdKey3Data4,
    rd_key3_data5: RdKey3Data5,
    rd_key3_data6: RdKey3Data6,
    rd_key3_data7: RdKey3Data7,
    rd_key4_data0: RdKey4Data0,
    rd_key4_data1: RdKey4Data1,
    rd_key4_data2: RdKey4Data2,
    rd_key4_data3: RdKey4Data3,
    rd_key4_data4: RdKey4Data4,
    rd_key4_data5: RdKey4Data5,
    rd_key4_data6: RdKey4Data6,
    rd_key4_data7: RdKey4Data7,
    rd_key5_data0: RdKey5Data0,
    rd_key5_data1: RdKey5Data1,
    rd_key5_data2: RdKey5Data2,
    rd_key5_data3: RdKey5Data3,
    rd_key5_data4: RdKey5Data4,
    rd_key5_data5: RdKey5Data5,
    rd_key5_data6: RdKey5Data6,
    rd_key5_data7: RdKey5Data7,
    rd_sys_part2_data0: RdSysPart2Data0,
    rd_sys_part2_data1: RdSysPart2Data1,
    rd_sys_part2_data2: RdSysPart2Data2,
    rd_sys_part2_data3: RdSysPart2Data3,
    rd_sys_part2_data4: RdSysPart2Data4,
    rd_sys_part2_data5: RdSysPart2Data5,
    rd_sys_part2_data6: RdSysPart2Data6,
    rd_sys_part2_data7: RdSysPart2Data7,
    rd_repeat_err0: RdRepeatErr0,
    rd_repeat_err1: RdRepeatErr1,
    rd_repeat_err2: RdRepeatErr2,
    rd_repeat_err3: RdRepeatErr3,
    _reserved99: [u8; 0x04],
    rd_repeat_err4: RdRepeatErr4,
    _reserved100: [u8; 0x2c],
    rd_rs_err0: RdRsErr0,
    rd_rs_err1: RdRsErr1,
    clk: Clk,
    conf: Conf,
    status: Status,
    cmd: Cmd,
    int_raw: IntRaw,
    int_st: IntSt,
    int_ena: IntEna,
    int_clr: IntClr,
    dac_conf: DacConf,
    rd_tim_conf: RdTimConf,
    wr_tim_conf1: WrTimConf1,
    wr_tim_conf2: WrTimConf2,
    _reserved114: [u8; 0x04],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - Register 0 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data0(&self) -> &PgmData0 {
        &self.pgm_data0
    }
    #[doc = "0x04 - Register 1 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data1(&self) -> &PgmData1 {
        &self.pgm_data1
    }
    #[doc = "0x08 - Register 2 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data2(&self) -> &PgmData2 {
        &self.pgm_data2
    }
    #[doc = "0x0c - Register 3 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data3(&self) -> &PgmData3 {
        &self.pgm_data3
    }
    #[doc = "0x10 - Register 4 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data4(&self) -> &PgmData4 {
        &self.pgm_data4
    }
    #[doc = "0x14 - Register 5 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data5(&self) -> &PgmData5 {
        &self.pgm_data5
    }
    #[doc = "0x18 - Register 6 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data6(&self) -> &PgmData6 {
        &self.pgm_data6
    }
    #[doc = "0x1c - Register 7 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data7(&self) -> &PgmData7 {
        &self.pgm_data7
    }
    #[doc = "0x20 - Register 0 that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value0(&self) -> &PgmCheckValue0 {
        &self.pgm_check_value0
    }
    #[doc = "0x24 - Register 1 that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value1(&self) -> &PgmCheckValue1 {
        &self.pgm_check_value1
    }
    #[doc = "0x28 - Register 2 that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value2(&self) -> &PgmCheckValue2 {
        &self.pgm_check_value2
    }
    #[doc = "0x2c - BLOCK0 data register 0."]
    #[inline(always)]
    pub const fn rd_wr_dis(&self) -> &RdWrDis {
        &self.rd_wr_dis
    }
    #[doc = "0x30 - BLOCK0 data register 1."]
    #[inline(always)]
    pub const fn rd_repeat_data0(&self) -> &RdRepeatData0 {
        &self.rd_repeat_data0
    }
    #[doc = "0x34 - BLOCK0 data register 2."]
    #[inline(always)]
    pub const fn rd_repeat_data1(&self) -> &RdRepeatData1 {
        &self.rd_repeat_data1
    }
    #[doc = "0x38 - BLOCK0 data register 3."]
    #[inline(always)]
    pub const fn rd_repeat_data2(&self) -> &RdRepeatData2 {
        &self.rd_repeat_data2
    }
    #[doc = "0x3c - BLOCK0 data register 4."]
    #[inline(always)]
    pub const fn rd_repeat_data3(&self) -> &RdRepeatData3 {
        &self.rd_repeat_data3
    }
    #[doc = "0x40 - BLOCK0 data register 5."]
    #[inline(always)]
    pub const fn rd_repeat_data4(&self) -> &RdRepeatData4 {
        &self.rd_repeat_data4
    }
    #[doc = "0x44 - BLOCK1 data register 0."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_0(&self) -> &RdMacSpiSys0 {
        &self.rd_mac_spi_sys_0
    }
    #[doc = "0x48 - BLOCK1 data register 1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_1(&self) -> &RdMacSpiSys1 {
        &self.rd_mac_spi_sys_1
    }
    #[doc = "0x4c - BLOCK1 data register 2."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_2(&self) -> &RdMacSpiSys2 {
        &self.rd_mac_spi_sys_2
    }
    #[doc = "0x50 - BLOCK1 data register 3."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_3(&self) -> &RdMacSpiSys3 {
        &self.rd_mac_spi_sys_3
    }
    #[doc = "0x54 - BLOCK1 data register 4."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_4(&self) -> &RdMacSpiSys4 {
        &self.rd_mac_spi_sys_4
    }
    #[doc = "0x58 - BLOCK1 data register 5."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_5(&self) -> &RdMacSpiSys5 {
        &self.rd_mac_spi_sys_5
    }
    #[doc = "0x5c - Register 0 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data0(&self) -> &RdSysPart1Data0 {
        &self.rd_sys_part1_data0
    }
    #[doc = "0x60 - Register 1 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data1(&self) -> &RdSysPart1Data1 {
        &self.rd_sys_part1_data1
    }
    #[doc = "0x64 - Register 2 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data2(&self) -> &RdSysPart1Data2 {
        &self.rd_sys_part1_data2
    }
    #[doc = "0x68 - Register 3 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data3(&self) -> &RdSysPart1Data3 {
        &self.rd_sys_part1_data3
    }
    #[doc = "0x6c - Register 4 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data4(&self) -> &RdSysPart1Data4 {
        &self.rd_sys_part1_data4
    }
    #[doc = "0x70 - Register 5 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data5(&self) -> &RdSysPart1Data5 {
        &self.rd_sys_part1_data5
    }
    #[doc = "0x74 - Register 6 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data6(&self) -> &RdSysPart1Data6 {
        &self.rd_sys_part1_data6
    }
    #[doc = "0x78 - Register 7 of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data7(&self) -> &RdSysPart1Data7 {
        &self.rd_sys_part1_data7
    }
    #[doc = "0x7c - Register 0 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data0(&self) -> &RdUsrData0 {
        &self.rd_usr_data0
    }
    #[doc = "0x80 - Register 1 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data1(&self) -> &RdUsrData1 {
        &self.rd_usr_data1
    }
    #[doc = "0x84 - Register 2 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data2(&self) -> &RdUsrData2 {
        &self.rd_usr_data2
    }
    #[doc = "0x88 - Register 3 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data3(&self) -> &RdUsrData3 {
        &self.rd_usr_data3
    }
    #[doc = "0x8c - Register 4 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data4(&self) -> &RdUsrData4 {
        &self.rd_usr_data4
    }
    #[doc = "0x90 - Register 5 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data5(&self) -> &RdUsrData5 {
        &self.rd_usr_data5
    }
    #[doc = "0x94 - Register 6 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data6(&self) -> &RdUsrData6 {
        &self.rd_usr_data6
    }
    #[doc = "0x98 - Register 7 of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data7(&self) -> &RdUsrData7 {
        &self.rd_usr_data7
    }
    #[doc = "0x9c - Register 0 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data0(&self) -> &RdKey0Data0 {
        &self.rd_key0_data0
    }
    #[doc = "0xa0 - Register 1 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data1(&self) -> &RdKey0Data1 {
        &self.rd_key0_data1
    }
    #[doc = "0xa4 - Register 2 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data2(&self) -> &RdKey0Data2 {
        &self.rd_key0_data2
    }
    #[doc = "0xa8 - Register 3 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data3(&self) -> &RdKey0Data3 {
        &self.rd_key0_data3
    }
    #[doc = "0xac - Register 4 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data4(&self) -> &RdKey0Data4 {
        &self.rd_key0_data4
    }
    #[doc = "0xb0 - Register 5 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data5(&self) -> &RdKey0Data5 {
        &self.rd_key0_data5
    }
    #[doc = "0xb4 - Register 6 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data6(&self) -> &RdKey0Data6 {
        &self.rd_key0_data6
    }
    #[doc = "0xb8 - Register 7 of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data7(&self) -> &RdKey0Data7 {
        &self.rd_key0_data7
    }
    #[doc = "0xbc - Register 0 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data0(&self) -> &RdKey1Data0 {
        &self.rd_key1_data0
    }
    #[doc = "0xc0 - Register 1 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data1(&self) -> &RdKey1Data1 {
        &self.rd_key1_data1
    }
    #[doc = "0xc4 - Register 2 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data2(&self) -> &RdKey1Data2 {
        &self.rd_key1_data2
    }
    #[doc = "0xc8 - Register 3 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data3(&self) -> &RdKey1Data3 {
        &self.rd_key1_data3
    }
    #[doc = "0xcc - Register 4 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data4(&self) -> &RdKey1Data4 {
        &self.rd_key1_data4
    }
    #[doc = "0xd0 - Register 5 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data5(&self) -> &RdKey1Data5 {
        &self.rd_key1_data5
    }
    #[doc = "0xd4 - Register 6 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data6(&self) -> &RdKey1Data6 {
        &self.rd_key1_data6
    }
    #[doc = "0xd8 - Register 7 of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data7(&self) -> &RdKey1Data7 {
        &self.rd_key1_data7
    }
    #[doc = "0xdc - Register 0 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data0(&self) -> &RdKey2Data0 {
        &self.rd_key2_data0
    }
    #[doc = "0xe0 - Register 1 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data1(&self) -> &RdKey2Data1 {
        &self.rd_key2_data1
    }
    #[doc = "0xe4 - Register 2 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data2(&self) -> &RdKey2Data2 {
        &self.rd_key2_data2
    }
    #[doc = "0xe8 - Register 3 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data3(&self) -> &RdKey2Data3 {
        &self.rd_key2_data3
    }
    #[doc = "0xec - Register 4 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data4(&self) -> &RdKey2Data4 {
        &self.rd_key2_data4
    }
    #[doc = "0xf0 - Register 5 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data5(&self) -> &RdKey2Data5 {
        &self.rd_key2_data5
    }
    #[doc = "0xf4 - Register 6 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data6(&self) -> &RdKey2Data6 {
        &self.rd_key2_data6
    }
    #[doc = "0xf8 - Register 7 of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data7(&self) -> &RdKey2Data7 {
        &self.rd_key2_data7
    }
    #[doc = "0xfc - Register 0 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data0(&self) -> &RdKey3Data0 {
        &self.rd_key3_data0
    }
    #[doc = "0x100 - Register 1 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data1(&self) -> &RdKey3Data1 {
        &self.rd_key3_data1
    }
    #[doc = "0x104 - Register 2 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data2(&self) -> &RdKey3Data2 {
        &self.rd_key3_data2
    }
    #[doc = "0x108 - Register 3 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data3(&self) -> &RdKey3Data3 {
        &self.rd_key3_data3
    }
    #[doc = "0x10c - Register 4 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data4(&self) -> &RdKey3Data4 {
        &self.rd_key3_data4
    }
    #[doc = "0x110 - Register 5 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data5(&self) -> &RdKey3Data5 {
        &self.rd_key3_data5
    }
    #[doc = "0x114 - Register 6 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data6(&self) -> &RdKey3Data6 {
        &self.rd_key3_data6
    }
    #[doc = "0x118 - Register 7 of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data7(&self) -> &RdKey3Data7 {
        &self.rd_key3_data7
    }
    #[doc = "0x11c - Register 0 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data0(&self) -> &RdKey4Data0 {
        &self.rd_key4_data0
    }
    #[doc = "0x120 - Register 1 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data1(&self) -> &RdKey4Data1 {
        &self.rd_key4_data1
    }
    #[doc = "0x124 - Register 2 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data2(&self) -> &RdKey4Data2 {
        &self.rd_key4_data2
    }
    #[doc = "0x128 - Register 3 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data3(&self) -> &RdKey4Data3 {
        &self.rd_key4_data3
    }
    #[doc = "0x12c - Register 4 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data4(&self) -> &RdKey4Data4 {
        &self.rd_key4_data4
    }
    #[doc = "0x130 - Register 5 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data5(&self) -> &RdKey4Data5 {
        &self.rd_key4_data5
    }
    #[doc = "0x134 - Register 6 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data6(&self) -> &RdKey4Data6 {
        &self.rd_key4_data6
    }
    #[doc = "0x138 - Register 7 of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data7(&self) -> &RdKey4Data7 {
        &self.rd_key4_data7
    }
    #[doc = "0x13c - Register 0 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data0(&self) -> &RdKey5Data0 {
        &self.rd_key5_data0
    }
    #[doc = "0x140 - Register 1 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data1(&self) -> &RdKey5Data1 {
        &self.rd_key5_data1
    }
    #[doc = "0x144 - Register 2 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data2(&self) -> &RdKey5Data2 {
        &self.rd_key5_data2
    }
    #[doc = "0x148 - Register 3 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data3(&self) -> &RdKey5Data3 {
        &self.rd_key5_data3
    }
    #[doc = "0x14c - Register 4 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data4(&self) -> &RdKey5Data4 {
        &self.rd_key5_data4
    }
    #[doc = "0x150 - Register 5 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data5(&self) -> &RdKey5Data5 {
        &self.rd_key5_data5
    }
    #[doc = "0x154 - Register 6 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data6(&self) -> &RdKey5Data6 {
        &self.rd_key5_data6
    }
    #[doc = "0x158 - Register 7 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data7(&self) -> &RdKey5Data7 {
        &self.rd_key5_data7
    }
    #[doc = "0x15c - Register 0 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data0(&self) -> &RdSysPart2Data0 {
        &self.rd_sys_part2_data0
    }
    #[doc = "0x160 - Register 1 of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data1(&self) -> &RdSysPart2Data1 {
        &self.rd_sys_part2_data1
    }
    #[doc = "0x164 - Register 2 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data2(&self) -> &RdSysPart2Data2 {
        &self.rd_sys_part2_data2
    }
    #[doc = "0x168 - Register 3 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data3(&self) -> &RdSysPart2Data3 {
        &self.rd_sys_part2_data3
    }
    #[doc = "0x16c - Register 4 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data4(&self) -> &RdSysPart2Data4 {
        &self.rd_sys_part2_data4
    }
    #[doc = "0x170 - Register 5 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data5(&self) -> &RdSysPart2Data5 {
        &self.rd_sys_part2_data5
    }
    #[doc = "0x174 - Register 6 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data6(&self) -> &RdSysPart2Data6 {
        &self.rd_sys_part2_data6
    }
    #[doc = "0x178 - Register 7 of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data7(&self) -> &RdSysPart2Data7 {
        &self.rd_sys_part2_data7
    }
    #[doc = "0x17c - Programming error record register 0 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err0(&self) -> &RdRepeatErr0 {
        &self.rd_repeat_err0
    }
    #[doc = "0x180 - Programming error record register 1 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err1(&self) -> &RdRepeatErr1 {
        &self.rd_repeat_err1
    }
    #[doc = "0x184 - Programming error record register 2 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err2(&self) -> &RdRepeatErr2 {
        &self.rd_repeat_err2
    }
    #[doc = "0x188 - Programming error record register 3 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err3(&self) -> &RdRepeatErr3 {
        &self.rd_repeat_err3
    }
    #[doc = "0x190 - Programming error record register 4 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err4(&self) -> &RdRepeatErr4 {
        &self.rd_repeat_err4
    }
    #[doc = "0x1c0 - Programming error record register 0 of BLOCK1-10."]
    #[inline(always)]
    pub const fn rd_rs_err0(&self) -> &RdRsErr0 {
        &self.rd_rs_err0
    }
    #[doc = "0x1c4 - Programming error record register 1 of BLOCK1-10."]
    #[inline(always)]
    pub const fn rd_rs_err1(&self) -> &RdRsErr1 {
        &self.rd_rs_err1
    }
    #[doc = "0x1c8 - eFuse clock configuration register."]
    #[inline(always)]
    pub const fn clk(&self) -> &Clk {
        &self.clk
    }
    #[doc = "0x1cc - eFuse operation mode configuration register."]
    #[inline(always)]
    pub const fn conf(&self) -> &Conf {
        &self.conf
    }
    #[doc = "0x1d0 - eFuse status register."]
    #[inline(always)]
    pub const fn status(&self) -> &Status {
        &self.status
    }
    #[doc = "0x1d4 - eFuse command register."]
    #[inline(always)]
    pub const fn cmd(&self) -> &Cmd {
        &self.cmd
    }
    #[doc = "0x1d8 - eFuse raw interrupt register."]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0x1dc - eFuse interrupt status register."]
    #[inline(always)]
    pub const fn int_st(&self) -> &IntSt {
        &self.int_st
    }
    #[doc = "0x1e0 - eFuse interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x1e4 - eFuse interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0x1e8 - Controls the eFuse programming voltage."]
    #[inline(always)]
    pub const fn dac_conf(&self) -> &DacConf {
        &self.dac_conf
    }
    #[doc = "0x1ec - Configures read timing parameters."]
    #[inline(always)]
    pub const fn rd_tim_conf(&self) -> &RdTimConf {
        &self.rd_tim_conf
    }
    #[doc = "0x1f0 - Configuration register 1 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf1(&self) -> &WrTimConf1 {
        &self.wr_tim_conf1
    }
    #[doc = "0x1f4 - Configuration register 2 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf2(&self) -> &WrTimConf2 {
        &self.wr_tim_conf2
    }
    #[doc = "0x1fc - eFuse version register."]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "PGM_DATA0 (rw) register accessor: Register 0 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data0`] module"]
#[doc(alias = "PGM_DATA0")]
pub type PgmData0 = crate::Reg<pgm_data0::PgmData0Spec>;
#[doc = "Register 0 that stores data to be programmed."]
pub mod pgm_data0;
#[doc = "PGM_DATA1 (rw) register accessor: Register 1 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data1`] module"]
#[doc(alias = "PGM_DATA1")]
pub type PgmData1 = crate::Reg<pgm_data1::PgmData1Spec>;
#[doc = "Register 1 that stores data to be programmed."]
pub mod pgm_data1;
#[doc = "PGM_DATA2 (rw) register accessor: Register 2 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data2`] module"]
#[doc(alias = "PGM_DATA2")]
pub type PgmData2 = crate::Reg<pgm_data2::PgmData2Spec>;
#[doc = "Register 2 that stores data to be programmed."]
pub mod pgm_data2;
#[doc = "PGM_DATA3 (rw) register accessor: Register 3 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data3`] module"]
#[doc(alias = "PGM_DATA3")]
pub type PgmData3 = crate::Reg<pgm_data3::PgmData3Spec>;
#[doc = "Register 3 that stores data to be programmed."]
pub mod pgm_data3;
#[doc = "PGM_DATA4 (rw) register accessor: Register 4 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data4`] module"]
#[doc(alias = "PGM_DATA4")]
pub type PgmData4 = crate::Reg<pgm_data4::PgmData4Spec>;
#[doc = "Register 4 that stores data to be programmed."]
pub mod pgm_data4;
#[doc = "PGM_DATA5 (rw) register accessor: Register 5 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data5`] module"]
#[doc(alias = "PGM_DATA5")]
pub type PgmData5 = crate::Reg<pgm_data5::PgmData5Spec>;
#[doc = "Register 5 that stores data to be programmed."]
pub mod pgm_data5;
#[doc = "PGM_DATA6 (rw) register accessor: Register 6 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data6`] module"]
#[doc(alias = "PGM_DATA6")]
pub type PgmData6 = crate::Reg<pgm_data6::PgmData6Spec>;
#[doc = "Register 6 that stores data to be programmed."]
pub mod pgm_data6;
#[doc = "PGM_DATA7 (rw) register accessor: Register 7 that stores data to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_data7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_data7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_data7`] module"]
#[doc(alias = "PGM_DATA7")]
pub type PgmData7 = crate::Reg<pgm_data7::PgmData7Spec>;
#[doc = "Register 7 that stores data to be programmed."]
pub mod pgm_data7;
#[doc = "PGM_CHECK_VALUE0 (rw) register accessor: Register 0 that stores the RS code to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_check_value0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_check_value0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_check_value0`] module"]
#[doc(alias = "PGM_CHECK_VALUE0")]
pub type PgmCheckValue0 = crate::Reg<pgm_check_value0::PgmCheckValue0Spec>;
#[doc = "Register 0 that stores the RS code to be programmed."]
pub mod pgm_check_value0;
#[doc = "PGM_CHECK_VALUE1 (rw) register accessor: Register 1 that stores the RS code to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_check_value1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_check_value1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_check_value1`] module"]
#[doc(alias = "PGM_CHECK_VALUE1")]
pub type PgmCheckValue1 = crate::Reg<pgm_check_value1::PgmCheckValue1Spec>;
#[doc = "Register 1 that stores the RS code to be programmed."]
pub mod pgm_check_value1;
#[doc = "PGM_CHECK_VALUE2 (rw) register accessor: Register 2 that stores the RS code to be programmed.\n\nYou can [`read`](crate::Reg::read) this register and get [`pgm_check_value2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pgm_check_value2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pgm_check_value2`] module"]
#[doc(alias = "PGM_CHECK_VALUE2")]
pub type PgmCheckValue2 = crate::Reg<pgm_check_value2::PgmCheckValue2Spec>;
#[doc = "Register 2 that stores the RS code to be programmed."]
pub mod pgm_check_value2;
#[doc = "RD_WR_DIS (r) register accessor: BLOCK0 data register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_wr_dis::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_wr_dis`] module"]
#[doc(alias = "RD_WR_DIS")]
pub type RdWrDis = crate::Reg<rd_wr_dis::RdWrDisSpec>;
#[doc = "BLOCK0 data register 0."]
pub mod rd_wr_dis;
#[doc = "RD_REPEAT_DATA0 (r) register accessor: BLOCK0 data register 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_data0`] module"]
#[doc(alias = "RD_REPEAT_DATA0")]
pub type RdRepeatData0 = crate::Reg<rd_repeat_data0::RdRepeatData0Spec>;
#[doc = "BLOCK0 data register 1."]
pub mod rd_repeat_data0;
#[doc = "RD_REPEAT_DATA1 (r) register accessor: BLOCK0 data register 2.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_data1`] module"]
#[doc(alias = "RD_REPEAT_DATA1")]
pub type RdRepeatData1 = crate::Reg<rd_repeat_data1::RdRepeatData1Spec>;
#[doc = "BLOCK0 data register 2."]
pub mod rd_repeat_data1;
#[doc = "RD_REPEAT_DATA2 (r) register accessor: BLOCK0 data register 3.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_data2`] module"]
#[doc(alias = "RD_REPEAT_DATA2")]
pub type RdRepeatData2 = crate::Reg<rd_repeat_data2::RdRepeatData2Spec>;
#[doc = "BLOCK0 data register 3."]
pub mod rd_repeat_data2;
#[doc = "RD_REPEAT_DATA3 (r) register accessor: BLOCK0 data register 4.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_data3`] module"]
#[doc(alias = "RD_REPEAT_DATA3")]
pub type RdRepeatData3 = crate::Reg<rd_repeat_data3::RdRepeatData3Spec>;
#[doc = "BLOCK0 data register 4."]
pub mod rd_repeat_data3;
#[doc = "RD_REPEAT_DATA4 (r) register accessor: BLOCK0 data register 5.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_data4`] module"]
#[doc(alias = "RD_REPEAT_DATA4")]
pub type RdRepeatData4 = crate::Reg<rd_repeat_data4::RdRepeatData4Spec>;
#[doc = "BLOCK0 data register 5."]
pub mod rd_repeat_data4;
#[doc = "RD_MAC_SPI_SYS_0 (r) register accessor: BLOCK1 data register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_mac_spi_sys_0`] module"]
#[doc(alias = "RD_MAC_SPI_SYS_0")]
pub type RdMacSpiSys0 = crate::Reg<rd_mac_spi_sys_0::RdMacSpiSys0Spec>;
#[doc = "BLOCK1 data register 0."]
pub mod rd_mac_spi_sys_0;
#[doc = "RD_MAC_SPI_SYS_1 (r) register accessor: BLOCK1 data register 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_mac_spi_sys_1`] module"]
#[doc(alias = "RD_MAC_SPI_SYS_1")]
pub type RdMacSpiSys1 = crate::Reg<rd_mac_spi_sys_1::RdMacSpiSys1Spec>;
#[doc = "BLOCK1 data register 1."]
pub mod rd_mac_spi_sys_1;
#[doc = "RD_MAC_SPI_SYS_2 (r) register accessor: BLOCK1 data register 2.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_mac_spi_sys_2`] module"]
#[doc(alias = "RD_MAC_SPI_SYS_2")]
pub type RdMacSpiSys2 = crate::Reg<rd_mac_spi_sys_2::RdMacSpiSys2Spec>;
#[doc = "BLOCK1 data register 2."]
pub mod rd_mac_spi_sys_2;
#[doc = "RD_MAC_SPI_SYS_3 (r) register accessor: BLOCK1 data register 3.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_mac_spi_sys_3`] module"]
#[doc(alias = "RD_MAC_SPI_SYS_3")]
pub type RdMacSpiSys3 = crate::Reg<rd_mac_spi_sys_3::RdMacSpiSys3Spec>;
#[doc = "BLOCK1 data register 3."]
pub mod rd_mac_spi_sys_3;
#[doc = "RD_MAC_SPI_SYS_4 (r) register accessor: BLOCK1 data register 4.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_mac_spi_sys_4`] module"]
#[doc(alias = "RD_MAC_SPI_SYS_4")]
pub type RdMacSpiSys4 = crate::Reg<rd_mac_spi_sys_4::RdMacSpiSys4Spec>;
#[doc = "BLOCK1 data register 4."]
pub mod rd_mac_spi_sys_4;
#[doc = "RD_MAC_SPI_SYS_5 (r) register accessor: BLOCK1 data register 5.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_mac_spi_sys_5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_mac_spi_sys_5`] module"]
#[doc(alias = "RD_MAC_SPI_SYS_5")]
pub type RdMacSpiSys5 = crate::Reg<rd_mac_spi_sys_5::RdMacSpiSys5Spec>;
#[doc = "BLOCK1 data register 5."]
pub mod rd_mac_spi_sys_5;
#[doc = "RD_SYS_PART1_DATA0 (r) register accessor: Register 0 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data0`] module"]
#[doc(alias = "RD_SYS_PART1_DATA0")]
pub type RdSysPart1Data0 = crate::Reg<rd_sys_part1_data0::RdSysPart1Data0Spec>;
#[doc = "Register 0 of BLOCK2 (system)."]
pub mod rd_sys_part1_data0;
#[doc = "RD_SYS_PART1_DATA1 (r) register accessor: Register 1 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data1`] module"]
#[doc(alias = "RD_SYS_PART1_DATA1")]
pub type RdSysPart1Data1 = crate::Reg<rd_sys_part1_data1::RdSysPart1Data1Spec>;
#[doc = "Register 1 of BLOCK2 (system)."]
pub mod rd_sys_part1_data1;
#[doc = "RD_SYS_PART1_DATA2 (r) register accessor: Register 2 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data2`] module"]
#[doc(alias = "RD_SYS_PART1_DATA2")]
pub type RdSysPart1Data2 = crate::Reg<rd_sys_part1_data2::RdSysPart1Data2Spec>;
#[doc = "Register 2 of BLOCK2 (system)."]
pub mod rd_sys_part1_data2;
#[doc = "RD_SYS_PART1_DATA3 (r) register accessor: Register 3 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data3`] module"]
#[doc(alias = "RD_SYS_PART1_DATA3")]
pub type RdSysPart1Data3 = crate::Reg<rd_sys_part1_data3::RdSysPart1Data3Spec>;
#[doc = "Register 3 of BLOCK2 (system)."]
pub mod rd_sys_part1_data3;
#[doc = "RD_SYS_PART1_DATA4 (r) register accessor: Register 4 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data4`] module"]
#[doc(alias = "RD_SYS_PART1_DATA4")]
pub type RdSysPart1Data4 = crate::Reg<rd_sys_part1_data4::RdSysPart1Data4Spec>;
#[doc = "Register 4 of BLOCK2 (system)."]
pub mod rd_sys_part1_data4;
#[doc = "RD_SYS_PART1_DATA5 (r) register accessor: Register 5 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data5`] module"]
#[doc(alias = "RD_SYS_PART1_DATA5")]
pub type RdSysPart1Data5 = crate::Reg<rd_sys_part1_data5::RdSysPart1Data5Spec>;
#[doc = "Register 5 of BLOCK2 (system)."]
pub mod rd_sys_part1_data5;
#[doc = "RD_SYS_PART1_DATA6 (r) register accessor: Register 6 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data6`] module"]
#[doc(alias = "RD_SYS_PART1_DATA6")]
pub type RdSysPart1Data6 = crate::Reg<rd_sys_part1_data6::RdSysPart1Data6Spec>;
#[doc = "Register 6 of BLOCK2 (system)."]
pub mod rd_sys_part1_data6;
#[doc = "RD_SYS_PART1_DATA7 (r) register accessor: Register 7 of BLOCK2 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part1_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part1_data7`] module"]
#[doc(alias = "RD_SYS_PART1_DATA7")]
pub type RdSysPart1Data7 = crate::Reg<rd_sys_part1_data7::RdSysPart1Data7Spec>;
#[doc = "Register 7 of BLOCK2 (system)."]
pub mod rd_sys_part1_data7;
#[doc = "RD_USR_DATA0 (r) register accessor: Register 0 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data0`] module"]
#[doc(alias = "RD_USR_DATA0")]
pub type RdUsrData0 = crate::Reg<rd_usr_data0::RdUsrData0Spec>;
#[doc = "Register 0 of BLOCK3 (user)."]
pub mod rd_usr_data0;
#[doc = "RD_USR_DATA1 (r) register accessor: Register 1 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data1`] module"]
#[doc(alias = "RD_USR_DATA1")]
pub type RdUsrData1 = crate::Reg<rd_usr_data1::RdUsrData1Spec>;
#[doc = "Register 1 of BLOCK3 (user)."]
pub mod rd_usr_data1;
#[doc = "RD_USR_DATA2 (r) register accessor: Register 2 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data2`] module"]
#[doc(alias = "RD_USR_DATA2")]
pub type RdUsrData2 = crate::Reg<rd_usr_data2::RdUsrData2Spec>;
#[doc = "Register 2 of BLOCK3 (user)."]
pub mod rd_usr_data2;
#[doc = "RD_USR_DATA3 (r) register accessor: Register 3 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data3`] module"]
#[doc(alias = "RD_USR_DATA3")]
pub type RdUsrData3 = crate::Reg<rd_usr_data3::RdUsrData3Spec>;
#[doc = "Register 3 of BLOCK3 (user)."]
pub mod rd_usr_data3;
#[doc = "RD_USR_DATA4 (r) register accessor: Register 4 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data4`] module"]
#[doc(alias = "RD_USR_DATA4")]
pub type RdUsrData4 = crate::Reg<rd_usr_data4::RdUsrData4Spec>;
#[doc = "Register 4 of BLOCK3 (user)."]
pub mod rd_usr_data4;
#[doc = "RD_USR_DATA5 (r) register accessor: Register 5 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data5`] module"]
#[doc(alias = "RD_USR_DATA5")]
pub type RdUsrData5 = crate::Reg<rd_usr_data5::RdUsrData5Spec>;
#[doc = "Register 5 of BLOCK3 (user)."]
pub mod rd_usr_data5;
#[doc = "RD_USR_DATA6 (r) register accessor: Register 6 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data6`] module"]
#[doc(alias = "RD_USR_DATA6")]
pub type RdUsrData6 = crate::Reg<rd_usr_data6::RdUsrData6Spec>;
#[doc = "Register 6 of BLOCK3 (user)."]
pub mod rd_usr_data6;
#[doc = "RD_USR_DATA7 (r) register accessor: Register 7 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_usr_data7`] module"]
#[doc(alias = "RD_USR_DATA7")]
pub type RdUsrData7 = crate::Reg<rd_usr_data7::RdUsrData7Spec>;
#[doc = "Register 7 of BLOCK3 (user)."]
pub mod rd_usr_data7;
#[doc = "RD_KEY0_DATA0 (r) register accessor: Register 0 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data0`] module"]
#[doc(alias = "RD_KEY0_DATA0")]
pub type RdKey0Data0 = crate::Reg<rd_key0_data0::RdKey0Data0Spec>;
#[doc = "Register 0 of BLOCK4 (KEY0)."]
pub mod rd_key0_data0;
#[doc = "RD_KEY0_DATA1 (r) register accessor: Register 1 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data1`] module"]
#[doc(alias = "RD_KEY0_DATA1")]
pub type RdKey0Data1 = crate::Reg<rd_key0_data1::RdKey0Data1Spec>;
#[doc = "Register 1 of BLOCK4 (KEY0)."]
pub mod rd_key0_data1;
#[doc = "RD_KEY0_DATA2 (r) register accessor: Register 2 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data2`] module"]
#[doc(alias = "RD_KEY0_DATA2")]
pub type RdKey0Data2 = crate::Reg<rd_key0_data2::RdKey0Data2Spec>;
#[doc = "Register 2 of BLOCK4 (KEY0)."]
pub mod rd_key0_data2;
#[doc = "RD_KEY0_DATA3 (r) register accessor: Register 3 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data3`] module"]
#[doc(alias = "RD_KEY0_DATA3")]
pub type RdKey0Data3 = crate::Reg<rd_key0_data3::RdKey0Data3Spec>;
#[doc = "Register 3 of BLOCK4 (KEY0)."]
pub mod rd_key0_data3;
#[doc = "RD_KEY0_DATA4 (r) register accessor: Register 4 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data4`] module"]
#[doc(alias = "RD_KEY0_DATA4")]
pub type RdKey0Data4 = crate::Reg<rd_key0_data4::RdKey0Data4Spec>;
#[doc = "Register 4 of BLOCK4 (KEY0)."]
pub mod rd_key0_data4;
#[doc = "RD_KEY0_DATA5 (r) register accessor: Register 5 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data5`] module"]
#[doc(alias = "RD_KEY0_DATA5")]
pub type RdKey0Data5 = crate::Reg<rd_key0_data5::RdKey0Data5Spec>;
#[doc = "Register 5 of BLOCK4 (KEY0)."]
pub mod rd_key0_data5;
#[doc = "RD_KEY0_DATA6 (r) register accessor: Register 6 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data6`] module"]
#[doc(alias = "RD_KEY0_DATA6")]
pub type RdKey0Data6 = crate::Reg<rd_key0_data6::RdKey0Data6Spec>;
#[doc = "Register 6 of BLOCK4 (KEY0)."]
pub mod rd_key0_data6;
#[doc = "RD_KEY0_DATA7 (r) register accessor: Register 7 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key0_data7`] module"]
#[doc(alias = "RD_KEY0_DATA7")]
pub type RdKey0Data7 = crate::Reg<rd_key0_data7::RdKey0Data7Spec>;
#[doc = "Register 7 of BLOCK4 (KEY0)."]
pub mod rd_key0_data7;
#[doc = "RD_KEY1_DATA0 (r) register accessor: Register 0 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data0`] module"]
#[doc(alias = "RD_KEY1_DATA0")]
pub type RdKey1Data0 = crate::Reg<rd_key1_data0::RdKey1Data0Spec>;
#[doc = "Register 0 of BLOCK5 (KEY1)."]
pub mod rd_key1_data0;
#[doc = "RD_KEY1_DATA1 (r) register accessor: Register 1 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data1`] module"]
#[doc(alias = "RD_KEY1_DATA1")]
pub type RdKey1Data1 = crate::Reg<rd_key1_data1::RdKey1Data1Spec>;
#[doc = "Register 1 of BLOCK5 (KEY1)."]
pub mod rd_key1_data1;
#[doc = "RD_KEY1_DATA2 (r) register accessor: Register 2 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data2`] module"]
#[doc(alias = "RD_KEY1_DATA2")]
pub type RdKey1Data2 = crate::Reg<rd_key1_data2::RdKey1Data2Spec>;
#[doc = "Register 2 of BLOCK5 (KEY1)."]
pub mod rd_key1_data2;
#[doc = "RD_KEY1_DATA3 (r) register accessor: Register 3 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data3`] module"]
#[doc(alias = "RD_KEY1_DATA3")]
pub type RdKey1Data3 = crate::Reg<rd_key1_data3::RdKey1Data3Spec>;
#[doc = "Register 3 of BLOCK5 (KEY1)."]
pub mod rd_key1_data3;
#[doc = "RD_KEY1_DATA4 (r) register accessor: Register 4 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data4`] module"]
#[doc(alias = "RD_KEY1_DATA4")]
pub type RdKey1Data4 = crate::Reg<rd_key1_data4::RdKey1Data4Spec>;
#[doc = "Register 4 of BLOCK5 (KEY1)."]
pub mod rd_key1_data4;
#[doc = "RD_KEY1_DATA5 (r) register accessor: Register 5 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data5`] module"]
#[doc(alias = "RD_KEY1_DATA5")]
pub type RdKey1Data5 = crate::Reg<rd_key1_data5::RdKey1Data5Spec>;
#[doc = "Register 5 of BLOCK5 (KEY1)."]
pub mod rd_key1_data5;
#[doc = "RD_KEY1_DATA6 (r) register accessor: Register 6 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data6`] module"]
#[doc(alias = "RD_KEY1_DATA6")]
pub type RdKey1Data6 = crate::Reg<rd_key1_data6::RdKey1Data6Spec>;
#[doc = "Register 6 of BLOCK5 (KEY1)."]
pub mod rd_key1_data6;
#[doc = "RD_KEY1_DATA7 (r) register accessor: Register 7 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key1_data7`] module"]
#[doc(alias = "RD_KEY1_DATA7")]
pub type RdKey1Data7 = crate::Reg<rd_key1_data7::RdKey1Data7Spec>;
#[doc = "Register 7 of BLOCK5 (KEY1)."]
pub mod rd_key1_data7;
#[doc = "RD_KEY2_DATA0 (r) register accessor: Register 0 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data0`] module"]
#[doc(alias = "RD_KEY2_DATA0")]
pub type RdKey2Data0 = crate::Reg<rd_key2_data0::RdKey2Data0Spec>;
#[doc = "Register 0 of BLOCK6 (KEY2)."]
pub mod rd_key2_data0;
#[doc = "RD_KEY2_DATA1 (r) register accessor: Register 1 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data1`] module"]
#[doc(alias = "RD_KEY2_DATA1")]
pub type RdKey2Data1 = crate::Reg<rd_key2_data1::RdKey2Data1Spec>;
#[doc = "Register 1 of BLOCK6 (KEY2)."]
pub mod rd_key2_data1;
#[doc = "RD_KEY2_DATA2 (r) register accessor: Register 2 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data2`] module"]
#[doc(alias = "RD_KEY2_DATA2")]
pub type RdKey2Data2 = crate::Reg<rd_key2_data2::RdKey2Data2Spec>;
#[doc = "Register 2 of BLOCK6 (KEY2)."]
pub mod rd_key2_data2;
#[doc = "RD_KEY2_DATA3 (r) register accessor: Register 3 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data3`] module"]
#[doc(alias = "RD_KEY2_DATA3")]
pub type RdKey2Data3 = crate::Reg<rd_key2_data3::RdKey2Data3Spec>;
#[doc = "Register 3 of BLOCK6 (KEY2)."]
pub mod rd_key2_data3;
#[doc = "RD_KEY2_DATA4 (r) register accessor: Register 4 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data4`] module"]
#[doc(alias = "RD_KEY2_DATA4")]
pub type RdKey2Data4 = crate::Reg<rd_key2_data4::RdKey2Data4Spec>;
#[doc = "Register 4 of BLOCK6 (KEY2)."]
pub mod rd_key2_data4;
#[doc = "RD_KEY2_DATA5 (r) register accessor: Register 5 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data5`] module"]
#[doc(alias = "RD_KEY2_DATA5")]
pub type RdKey2Data5 = crate::Reg<rd_key2_data5::RdKey2Data5Spec>;
#[doc = "Register 5 of BLOCK6 (KEY2)."]
pub mod rd_key2_data5;
#[doc = "RD_KEY2_DATA6 (r) register accessor: Register 6 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data6`] module"]
#[doc(alias = "RD_KEY2_DATA6")]
pub type RdKey2Data6 = crate::Reg<rd_key2_data6::RdKey2Data6Spec>;
#[doc = "Register 6 of BLOCK6 (KEY2)."]
pub mod rd_key2_data6;
#[doc = "RD_KEY2_DATA7 (r) register accessor: Register 7 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key2_data7`] module"]
#[doc(alias = "RD_KEY2_DATA7")]
pub type RdKey2Data7 = crate::Reg<rd_key2_data7::RdKey2Data7Spec>;
#[doc = "Register 7 of BLOCK6 (KEY2)."]
pub mod rd_key2_data7;
#[doc = "RD_KEY3_DATA0 (r) register accessor: Register 0 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data0`] module"]
#[doc(alias = "RD_KEY3_DATA0")]
pub type RdKey3Data0 = crate::Reg<rd_key3_data0::RdKey3Data0Spec>;
#[doc = "Register 0 of BLOCK7 (KEY3)."]
pub mod rd_key3_data0;
#[doc = "RD_KEY3_DATA1 (r) register accessor: Register 1 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data1`] module"]
#[doc(alias = "RD_KEY3_DATA1")]
pub type RdKey3Data1 = crate::Reg<rd_key3_data1::RdKey3Data1Spec>;
#[doc = "Register 1 of BLOCK7 (KEY3)."]
pub mod rd_key3_data1;
#[doc = "RD_KEY3_DATA2 (r) register accessor: Register 2 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data2`] module"]
#[doc(alias = "RD_KEY3_DATA2")]
pub type RdKey3Data2 = crate::Reg<rd_key3_data2::RdKey3Data2Spec>;
#[doc = "Register 2 of BLOCK7 (KEY3)."]
pub mod rd_key3_data2;
#[doc = "RD_KEY3_DATA3 (r) register accessor: Register 3 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data3`] module"]
#[doc(alias = "RD_KEY3_DATA3")]
pub type RdKey3Data3 = crate::Reg<rd_key3_data3::RdKey3Data3Spec>;
#[doc = "Register 3 of BLOCK7 (KEY3)."]
pub mod rd_key3_data3;
#[doc = "RD_KEY3_DATA4 (r) register accessor: Register 4 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data4`] module"]
#[doc(alias = "RD_KEY3_DATA4")]
pub type RdKey3Data4 = crate::Reg<rd_key3_data4::RdKey3Data4Spec>;
#[doc = "Register 4 of BLOCK7 (KEY3)."]
pub mod rd_key3_data4;
#[doc = "RD_KEY3_DATA5 (r) register accessor: Register 5 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data5`] module"]
#[doc(alias = "RD_KEY3_DATA5")]
pub type RdKey3Data5 = crate::Reg<rd_key3_data5::RdKey3Data5Spec>;
#[doc = "Register 5 of BLOCK7 (KEY3)."]
pub mod rd_key3_data5;
#[doc = "RD_KEY3_DATA6 (r) register accessor: Register 6 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data6`] module"]
#[doc(alias = "RD_KEY3_DATA6")]
pub type RdKey3Data6 = crate::Reg<rd_key3_data6::RdKey3Data6Spec>;
#[doc = "Register 6 of BLOCK7 (KEY3)."]
pub mod rd_key3_data6;
#[doc = "RD_KEY3_DATA7 (r) register accessor: Register 7 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key3_data7`] module"]
#[doc(alias = "RD_KEY3_DATA7")]
pub type RdKey3Data7 = crate::Reg<rd_key3_data7::RdKey3Data7Spec>;
#[doc = "Register 7 of BLOCK7 (KEY3)."]
pub mod rd_key3_data7;
#[doc = "RD_KEY4_DATA0 (r) register accessor: Register 0 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data0`] module"]
#[doc(alias = "RD_KEY4_DATA0")]
pub type RdKey4Data0 = crate::Reg<rd_key4_data0::RdKey4Data0Spec>;
#[doc = "Register 0 of BLOCK8 (KEY4)."]
pub mod rd_key4_data0;
#[doc = "RD_KEY4_DATA1 (r) register accessor: Register 1 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data1`] module"]
#[doc(alias = "RD_KEY4_DATA1")]
pub type RdKey4Data1 = crate::Reg<rd_key4_data1::RdKey4Data1Spec>;
#[doc = "Register 1 of BLOCK8 (KEY4)."]
pub mod rd_key4_data1;
#[doc = "RD_KEY4_DATA2 (r) register accessor: Register 2 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data2`] module"]
#[doc(alias = "RD_KEY4_DATA2")]
pub type RdKey4Data2 = crate::Reg<rd_key4_data2::RdKey4Data2Spec>;
#[doc = "Register 2 of BLOCK8 (KEY4)."]
pub mod rd_key4_data2;
#[doc = "RD_KEY4_DATA3 (r) register accessor: Register 3 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data3`] module"]
#[doc(alias = "RD_KEY4_DATA3")]
pub type RdKey4Data3 = crate::Reg<rd_key4_data3::RdKey4Data3Spec>;
#[doc = "Register 3 of BLOCK8 (KEY4)."]
pub mod rd_key4_data3;
#[doc = "RD_KEY4_DATA4 (r) register accessor: Register 4 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data4`] module"]
#[doc(alias = "RD_KEY4_DATA4")]
pub type RdKey4Data4 = crate::Reg<rd_key4_data4::RdKey4Data4Spec>;
#[doc = "Register 4 of BLOCK8 (KEY4)."]
pub mod rd_key4_data4;
#[doc = "RD_KEY4_DATA5 (r) register accessor: Register 5 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data5`] module"]
#[doc(alias = "RD_KEY4_DATA5")]
pub type RdKey4Data5 = crate::Reg<rd_key4_data5::RdKey4Data5Spec>;
#[doc = "Register 5 of BLOCK8 (KEY4)."]
pub mod rd_key4_data5;
#[doc = "RD_KEY4_DATA6 (r) register accessor: Register 6 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data6`] module"]
#[doc(alias = "RD_KEY4_DATA6")]
pub type RdKey4Data6 = crate::Reg<rd_key4_data6::RdKey4Data6Spec>;
#[doc = "Register 6 of BLOCK8 (KEY4)."]
pub mod rd_key4_data6;
#[doc = "RD_KEY4_DATA7 (r) register accessor: Register 7 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key4_data7`] module"]
#[doc(alias = "RD_KEY4_DATA7")]
pub type RdKey4Data7 = crate::Reg<rd_key4_data7::RdKey4Data7Spec>;
#[doc = "Register 7 of BLOCK8 (KEY4)."]
pub mod rd_key4_data7;
#[doc = "RD_KEY5_DATA0 (r) register accessor: Register 0 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data0`] module"]
#[doc(alias = "RD_KEY5_DATA0")]
pub type RdKey5Data0 = crate::Reg<rd_key5_data0::RdKey5Data0Spec>;
#[doc = "Register 0 of BLOCK9 (KEY5)."]
pub mod rd_key5_data0;
#[doc = "RD_KEY5_DATA1 (r) register accessor: Register 1 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data1`] module"]
#[doc(alias = "RD_KEY5_DATA1")]
pub type RdKey5Data1 = crate::Reg<rd_key5_data1::RdKey5Data1Spec>;
#[doc = "Register 1 of BLOCK9 (KEY5)."]
pub mod rd_key5_data1;
#[doc = "RD_KEY5_DATA2 (r) register accessor: Register 2 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data2`] module"]
#[doc(alias = "RD_KEY5_DATA2")]
pub type RdKey5Data2 = crate::Reg<rd_key5_data2::RdKey5Data2Spec>;
#[doc = "Register 2 of BLOCK9 (KEY5)."]
pub mod rd_key5_data2;
#[doc = "RD_KEY5_DATA3 (r) register accessor: Register 3 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data3`] module"]
#[doc(alias = "RD_KEY5_DATA3")]
pub type RdKey5Data3 = crate::Reg<rd_key5_data3::RdKey5Data3Spec>;
#[doc = "Register 3 of BLOCK9 (KEY5)."]
pub mod rd_key5_data3;
#[doc = "RD_KEY5_DATA4 (r) register accessor: Register 4 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data4`] module"]
#[doc(alias = "RD_KEY5_DATA4")]
pub type RdKey5Data4 = crate::Reg<rd_key5_data4::RdKey5Data4Spec>;
#[doc = "Register 4 of BLOCK9 (KEY5)."]
pub mod rd_key5_data4;
#[doc = "RD_KEY5_DATA5 (r) register accessor: Register 5 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data5`] module"]
#[doc(alias = "RD_KEY5_DATA5")]
pub type RdKey5Data5 = crate::Reg<rd_key5_data5::RdKey5Data5Spec>;
#[doc = "Register 5 of BLOCK9 (KEY5)."]
pub mod rd_key5_data5;
#[doc = "RD_KEY5_DATA6 (r) register accessor: Register 6 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data6`] module"]
#[doc(alias = "RD_KEY5_DATA6")]
pub type RdKey5Data6 = crate::Reg<rd_key5_data6::RdKey5Data6Spec>;
#[doc = "Register 6 of BLOCK9 (KEY5)."]
pub mod rd_key5_data6;
#[doc = "RD_KEY5_DATA7 (r) register accessor: Register 7 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_key5_data7`] module"]
#[doc(alias = "RD_KEY5_DATA7")]
pub type RdKey5Data7 = crate::Reg<rd_key5_data7::RdKey5Data7Spec>;
#[doc = "Register 7 of BLOCK9 (KEY5)."]
pub mod rd_key5_data7;
#[doc = "RD_SYS_PART2_DATA0 (r) register accessor: Register 0 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data0`] module"]
#[doc(alias = "RD_SYS_PART2_DATA0")]
pub type RdSysPart2Data0 = crate::Reg<rd_sys_part2_data0::RdSysPart2Data0Spec>;
#[doc = "Register 0 of BLOCK10 (system)."]
pub mod rd_sys_part2_data0;
#[doc = "RD_SYS_PART2_DATA1 (r) register accessor: Register 1 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data1`] module"]
#[doc(alias = "RD_SYS_PART2_DATA1")]
pub type RdSysPart2Data1 = crate::Reg<rd_sys_part2_data1::RdSysPart2Data1Spec>;
#[doc = "Register 1 of BLOCK9 (KEY5)."]
pub mod rd_sys_part2_data1;
#[doc = "RD_SYS_PART2_DATA2 (r) register accessor: Register 2 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data2`] module"]
#[doc(alias = "RD_SYS_PART2_DATA2")]
pub type RdSysPart2Data2 = crate::Reg<rd_sys_part2_data2::RdSysPart2Data2Spec>;
#[doc = "Register 2 of BLOCK10 (system)."]
pub mod rd_sys_part2_data2;
#[doc = "RD_SYS_PART2_DATA3 (r) register accessor: Register 3 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data3`] module"]
#[doc(alias = "RD_SYS_PART2_DATA3")]
pub type RdSysPart2Data3 = crate::Reg<rd_sys_part2_data3::RdSysPart2Data3Spec>;
#[doc = "Register 3 of BLOCK10 (system)."]
pub mod rd_sys_part2_data3;
#[doc = "RD_SYS_PART2_DATA4 (r) register accessor: Register 4 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data4`] module"]
#[doc(alias = "RD_SYS_PART2_DATA4")]
pub type RdSysPart2Data4 = crate::Reg<rd_sys_part2_data4::RdSysPart2Data4Spec>;
#[doc = "Register 4 of BLOCK10 (system)."]
pub mod rd_sys_part2_data4;
#[doc = "RD_SYS_PART2_DATA5 (r) register accessor: Register 5 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data5::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data5`] module"]
#[doc(alias = "RD_SYS_PART2_DATA5")]
pub type RdSysPart2Data5 = crate::Reg<rd_sys_part2_data5::RdSysPart2Data5Spec>;
#[doc = "Register 5 of BLOCK10 (system)."]
pub mod rd_sys_part2_data5;
#[doc = "RD_SYS_PART2_DATA6 (r) register accessor: Register 6 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data6::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data6`] module"]
#[doc(alias = "RD_SYS_PART2_DATA6")]
pub type RdSysPart2Data6 = crate::Reg<rd_sys_part2_data6::RdSysPart2Data6Spec>;
#[doc = "Register 6 of BLOCK10 (system)."]
pub mod rd_sys_part2_data6;
#[doc = "RD_SYS_PART2_DATA7 (r) register accessor: Register 7 of BLOCK10 (system).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_sys_part2_data7::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_sys_part2_data7`] module"]
#[doc(alias = "RD_SYS_PART2_DATA7")]
pub type RdSysPart2Data7 = crate::Reg<rd_sys_part2_data7::RdSysPart2Data7Spec>;
#[doc = "Register 7 of BLOCK10 (system)."]
pub mod rd_sys_part2_data7;
#[doc = "RD_REPEAT_ERR0 (r) register accessor: Programming error record register 0 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_err0`] module"]
#[doc(alias = "RD_REPEAT_ERR0")]
pub type RdRepeatErr0 = crate::Reg<rd_repeat_err0::RdRepeatErr0Spec>;
#[doc = "Programming error record register 0 of BLOCK0."]
pub mod rd_repeat_err0;
#[doc = "RD_REPEAT_ERR1 (r) register accessor: Programming error record register 1 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_err1`] module"]
#[doc(alias = "RD_REPEAT_ERR1")]
pub type RdRepeatErr1 = crate::Reg<rd_repeat_err1::RdRepeatErr1Spec>;
#[doc = "Programming error record register 1 of BLOCK0."]
pub mod rd_repeat_err1;
#[doc = "RD_REPEAT_ERR2 (r) register accessor: Programming error record register 2 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_err2`] module"]
#[doc(alias = "RD_REPEAT_ERR2")]
pub type RdRepeatErr2 = crate::Reg<rd_repeat_err2::RdRepeatErr2Spec>;
#[doc = "Programming error record register 2 of BLOCK0."]
pub mod rd_repeat_err2;
#[doc = "RD_REPEAT_ERR3 (r) register accessor: Programming error record register 3 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_err3`] module"]
#[doc(alias = "RD_REPEAT_ERR3")]
pub type RdRepeatErr3 = crate::Reg<rd_repeat_err3::RdRepeatErr3Spec>;
#[doc = "Programming error record register 3 of BLOCK0."]
pub mod rd_repeat_err3;
#[doc = "RD_REPEAT_ERR4 (r) register accessor: Programming error record register 4 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_repeat_err4`] module"]
#[doc(alias = "RD_REPEAT_ERR4")]
pub type RdRepeatErr4 = crate::Reg<rd_repeat_err4::RdRepeatErr4Spec>;
#[doc = "Programming error record register 4 of BLOCK0."]
pub mod rd_repeat_err4;
#[doc = "RD_RS_ERR0 (r) register accessor: Programming error record register 0 of BLOCK1-10.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_rs_err0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_rs_err0`] module"]
#[doc(alias = "RD_RS_ERR0")]
pub type RdRsErr0 = crate::Reg<rd_rs_err0::RdRsErr0Spec>;
#[doc = "Programming error record register 0 of BLOCK1-10."]
pub mod rd_rs_err0;
#[doc = "RD_RS_ERR1 (r) register accessor: Programming error record register 1 of BLOCK1-10.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_rs_err1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_rs_err1`] module"]
#[doc(alias = "RD_RS_ERR1")]
pub type RdRsErr1 = crate::Reg<rd_rs_err1::RdRsErr1Spec>;
#[doc = "Programming error record register 1 of BLOCK1-10."]
pub mod rd_rs_err1;
#[doc = "CLK (rw) register accessor: eFuse clock configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`clk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clk`] module"]
#[doc(alias = "CLK")]
pub type Clk = crate::Reg<clk::ClkSpec>;
#[doc = "eFuse clock configuration register."]
pub mod clk;
#[doc = "CONF (rw) register accessor: eFuse operation mode configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@conf`] module"]
#[doc(alias = "CONF")]
pub type Conf = crate::Reg<conf::ConfSpec>;
#[doc = "eFuse operation mode configuration register."]
pub mod conf;
#[doc = "STATUS (r) register accessor: eFuse status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@status`] module"]
#[doc(alias = "STATUS")]
pub type Status = crate::Reg<status::StatusSpec>;
#[doc = "eFuse status register."]
pub mod status;
#[doc = "CMD (rw) register accessor: eFuse command register.\n\nYou can [`read`](crate::Reg::read) this register and get [`cmd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmd`] module"]
#[doc(alias = "CMD")]
pub type Cmd = crate::Reg<cmd::CmdSpec>;
#[doc = "eFuse command register."]
pub mod cmd;
#[doc = "INT_RAW (rw) register accessor: eFuse raw interrupt register.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "eFuse raw interrupt register."]
pub mod int_raw;
#[doc = "INT_ST (r) register accessor: eFuse interrupt status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
#[doc(alias = "INT_ST")]
pub type IntSt = crate::Reg<int_st::IntStSpec>;
#[doc = "eFuse interrupt status register."]
pub mod int_st;
#[doc = "INT_ENA (rw) register accessor: eFuse interrupt enable register.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "eFuse interrupt enable register."]
pub mod int_ena;
#[doc = "INT_CLR (w) register accessor: eFuse interrupt clear register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "eFuse interrupt clear register."]
pub mod int_clr;
#[doc = "DAC_CONF (rw) register accessor: Controls the eFuse programming voltage.\n\nYou can [`read`](crate::Reg::read) this register and get [`dac_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dac_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dac_conf`] module"]
#[doc(alias = "DAC_CONF")]
pub type DacConf = crate::Reg<dac_conf::DacConfSpec>;
#[doc = "Controls the eFuse programming voltage."]
pub mod dac_conf;
#[doc = "RD_TIM_CONF (rw) register accessor: Configures read timing parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_tim_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rd_tim_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_tim_conf`] module"]
#[doc(alias = "RD_TIM_CONF")]
pub type RdTimConf = crate::Reg<rd_tim_conf::RdTimConfSpec>;
#[doc = "Configures read timing parameters."]
pub mod rd_tim_conf;
#[doc = "WR_TIM_CONF1 (rw) register accessor: Configuration register 1 of eFuse programming timing parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`wr_tim_conf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wr_tim_conf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wr_tim_conf1`] module"]
#[doc(alias = "WR_TIM_CONF1")]
pub type WrTimConf1 = crate::Reg<wr_tim_conf1::WrTimConf1Spec>;
#[doc = "Configuration register 1 of eFuse programming timing parameters."]
pub mod wr_tim_conf1;
#[doc = "WR_TIM_CONF2 (rw) register accessor: Configuration register 2 of eFuse programming timing parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`wr_tim_conf2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wr_tim_conf2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wr_tim_conf2`] module"]
#[doc(alias = "WR_TIM_CONF2")]
pub type WrTimConf2 = crate::Reg<wr_tim_conf2::WrTimConf2Spec>;
#[doc = "Configuration register 2 of eFuse programming timing parameters."]
pub mod wr_tim_conf2;
#[doc = "DATE (rw) register accessor: eFuse version register.\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "eFuse version register."]
pub mod date;
