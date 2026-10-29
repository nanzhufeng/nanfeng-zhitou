import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.util.Arrays;
import java.util.zip.CRC32;
import javax.imageio.ImageIO;

/** Pure JVM contract of the exact PNG boundary called by the Android parent. No device or PDF. */
public final class BrokerPdfPngContract {
    static Object validator;
    static Method validate;
    static int rejected;
    static void check(byte[] bytes, int width, int height) throws Exception {
        try { validate.invoke(validator, bytes, width, height); }
        catch (InvocationTargetException error) {
            if (error.getCause() instanceof IllegalArgumentException) throw (IllegalArgumentException) error.getCause();
            throw error;
        }
    }
    static void reject(byte[] bytes, int width, int height) throws Exception {
        try { check(bytes, width, height); }
        catch (IllegalArgumentException expected) { rejected++; return; }
        throw new AssertionError("Unsafe PNG was accepted");
    }
    static byte[] chunk(String type, byte[] data) throws Exception {
        byte[] tag=type.getBytes("US-ASCII");CRC32 crc=new CRC32();crc.update(tag);crc.update(data);
        return ByteBuffer.allocate(data.length+12).putInt(data.length).put(tag).put(data).putInt((int)crc.getValue()).array();
    }
    static byte[] join(byte[]... rows) throws Exception {
        ByteArrayOutputStream stream=new ByteArrayOutputStream();for(byte[] row:rows)stream.write(row);return stream.toByteArray();
    }
    public static void main(String[] args) throws Exception {
        Class<?> type=Class.forName("com.nanzhufeng.zhitou.poc.BrokerPdfPng");validator=type.getField("INSTANCE").get(null);validate=type.getMethod("validate",byte[].class,int.class,int.class);
        ByteArrayOutputStream stream=new ByteArrayOutputStream();ImageIO.write(new BufferedImage(4,3,BufferedImage.TYPE_INT_ARGB),"PNG",stream);byte[] valid=stream.toByteArray();check(valid,4,3);
        byte[] signature=Arrays.copyOf(valid,8),header=Arrays.copyOfRange(valid,8,33),end=chunk("IEND",new byte[0]);
        reject(Arrays.copyOf(valid,24),4,3);
        byte[] badCrc=valid.clone();badCrc[badCrc.length-1]^=1;reject(badCrc,4,3);
        reject(join(valid,new byte[]{1}),4,3);
        reject(join(Arrays.copyOf(valid,valid.length-12),chunk("acTL",new byte[8]),end),4,3);
        reject(join(Arrays.copyOf(valid,valid.length-12),chunk("fdAT",new byte[4]),end),4,3);
        reject(join(signature,header,header,Arrays.copyOfRange(valid,33,valid.length)),4,3);
        reject(join(signature,header,end),4,3);
        reject(valid,5,3);reject(valid,1281,3);
        byte[] overflow=valid.clone();ByteBuffer.wrap(overflow,8,4).putInt(Integer.MAX_VALUE);reject(overflow,4,3);
        byte[] depth=Arrays.copyOfRange(valid,16,29);depth[8]=16;reject(join(signature,chunk("IHDR",depth),Arrays.copyOfRange(valid,33,valid.length)),4,3);
        System.out.println("PNG boundary: 1 real ImageIO PNG accepted; "+rejected+" unsafe forms rejected.");
    }
}
