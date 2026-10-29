package com.nanzhufeng.zhitou.poc

import java.util.zip.CRC32

/** Parent-side boundary for a single bounded, non-animated renderer PNG. */
internal object BrokerPdfPng {
    fun validate(bytes: ByteArray, width: Int, height: Int) {
        require(width in 1..1280 && height in 1..1800 && bytes.size in 45..4*1024*1024)
        require(bytes.copyOfRange(0,8).contentEquals(byteArrayOf(-119,80,78,71,13,10,26,10)))
        fun unsigned(at: Int): Long {
            var value=0L
            for(index in at until at+4)value=(value shl 8) or (bytes[index].toLong() and 255)
            return value
        }
        var offset=8;var chunks=0;var data=false;var dataClosed=false
        while(offset<=bytes.size-12) {
            require(++chunks<=1024)
            val size=unsigned(offset)
            require(size<=bytes.size.toLong()-offset-12)
            val length=size.toInt();val end=offset+12+length
            val type=String(bytes,offset+4,4,Charsets.US_ASCII)
            val crc=CRC32();crc.update(bytes,offset+4,length+4)
            require(crc.value==unsigned(offset+8+length))
            require(offset!=8 || type=="IHDR")
            when(type) {
                "IHDR" -> {
                    require(offset==8 && length==13)
                    require(unsigned(offset+8)==width.toLong() && unsigned(offset+12)==height.toLong())
                    require(bytes[offset+16].toInt()==8 && bytes[offset+17].toInt() in listOf(2,6))
                    require(bytes[offset+18].toInt()==0 && bytes[offset+19].toInt()==0 && bytes[offset+20].toInt()==0)
                }
                "IDAT" -> {require(!dataClosed && length>0);data=true}
                "IEND" -> {require(length==0 && data && end==bytes.size);return}
                "sRGB" -> {require(!data && length==1 && bytes[offset+8].toInt() in 0..3)}
                "gAMA" -> {require(!data && length==4)}
                "cHRM" -> {require(!data && length==32)}
                "sBIT" -> {require(!data && length in 3..4)}
                "pHYs" -> {require(!data && length==9 && bytes[offset+16].toInt() in 0..1)}
                else -> throw IllegalArgumentException("Unsupported PNG chunk")
            }
            if(data && type!="IDAT")dataClosed=true
            offset=end
        }
        throw IllegalArgumentException("Incomplete PNG")
    }
}
