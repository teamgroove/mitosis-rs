package mitosisrs;

public class MitosisException extends RuntimeException {
    public MitosisException(String message) {
        super(message);
    }

    public MitosisException(String message, Throwable cause) {
        super(message, cause);
    }
}
